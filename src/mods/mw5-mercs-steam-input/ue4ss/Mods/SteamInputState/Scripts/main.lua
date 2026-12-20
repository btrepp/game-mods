-- SteamInputState: tells steam-input-bridge which mode the game is in, so Steam
-- switches action sets (and their bindings, labels, gyro) with the game.
-- Writes one word to steam_input_state.txt next to the game exe whenever it changes:
--   piloting    the player's mech is the view, the game isn't paused and no mouse cursor is up
--   menu        otherwise (front end, hangar, pause menu, ...)
-- See ../../../../FINDINGS.md. Runs on the game thread: reading UObjects from LoopAsync
-- isn't safe.
local last = ""

local function write_state(st)
    if st == last then return end
    last = st
    local f = io.open("steam_input_state.txt", "w")
    if f then f:write(st .. "\n"); f:close() end
    print("[SteamInputState] " .. st .. "\n")
end

-- FindFirstOf walks the whole object array (slow when UE4SS's hash lookups are off), so the
-- controller is kept while valid and looked for again only every RETRY ticks.
local RETRY, tick, missed = 20, 0, -20
local controller

local function player_controller()
    if controller and controller:IsValid() then return controller end
    if tick - missed < RETRY then return nil end
    controller = FindFirstOf("PlayerController")
    if not (controller and controller:IsValid()) then controller = nil; missed = tick end
    return controller
end

local function piloted_mech(pc)
    local pawn = pc and pc.Pawn
    if not (pawn and pawn:IsValid()) then return nil end
    local ih = pawn.MechInputHandler
    if not (ih and ih:IsValid()) then return nil end
    return pawn, ih
end

local statics
local function paused(pc)
    if not (statics and statics:IsValid()) then statics = StaticFindObject("/Script/Engine.Default__GameplayStatics") end
    return statics:IsGamePaused(pc)
end

local function game_state()
    local pc = player_controller()
    if not piloted_mech(pc) then return "menu" end
    if pc.bShowMouseCursor or paused(pc) then return "menu" end
    local view = pc:GetViewTarget()
    if not (view and view:IsValid() and view:GetAddress() == pc.Pawn:GetAddress()) then return "menu" end
    return "piloting"
end

-- For the bridge's "game" targets: where the game's input bindings and their handler objects
-- live, written to steam_input_bind.txt whenever the piloted mech changes. The bridge reads
-- the bindings (Unreal's UInputComponent) itself and calls the handlers natively.
--   comp <addr>          an input component (player controller, pawn)
--   obj <addr>           an object handlers may be bound to (controller, pawn, mech input handler)
--   name <index> <Name>  FName comparison index of every input action/axis name
local bound_pawn = -1
local function export_bindings()
    local pc = player_controller()
    local pawn, handler = piloted_mech(pc)
    local key = pawn and pawn:GetAddress() or 0
    if key == bound_pawn then return end
    bound_pawn = key
    local f = io.open("steam_input_bind.tmp", "w")
    if not f then return end
    if pawn then
        for _, c in ipairs({ pc.InputComponent, pawn.InputComponent }) do
            if c and c:IsValid() then f:write(string.format("comp %x\n", c:GetAddress())) end
        end
        f:write(string.format("obj %x\nobj %x\nobj %x\n", pc:GetAddress(), pawn:GetAddress(), handler:GetAddress()))
        local settings = StaticFindObject("/Script/Engine.Default__InputSettings")
        for _, field in ipairs({ "ActionMappings", "AxisMappings" }) do
            local arr = settings[field]
            for i = 1, #arr do
                local nm = (field == "ActionMappings") and arr[i].ActionName or arr[i].AxisName
                f:write(string.format("name %d %s\n", nm:GetComparisonIndex(), nm:ToString()))
            end
        end
    end
    f:close()
    os.remove("steam_input_bind.txt")
    os.rename("steam_input_bind.tmp", "steam_input_bind.txt")
    print("[SteamInputState] bindings exported\n")
end

LoopInGameThreadWithDelay(250, function()
    tick = tick + 1
    local ok, st = pcall(game_state)
    if ok then write_state(st) else print("[SteamInputState] " .. tostring(st) .. "\n") end
    local ok2, err = pcall(export_bindings)
    if not ok2 then print("[SteamInputState] bindings: " .. tostring(err) .. "\n") end
    return false
end)
write_state("menu")
