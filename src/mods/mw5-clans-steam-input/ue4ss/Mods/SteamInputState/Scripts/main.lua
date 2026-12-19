-- SteamInputState: tells steam-input-bridge which mode the game is in, so Steam
-- switches action sets (and their bindings, labels, gyro) with the game.
-- Writes one word to steam_input_state.txt next to the game exe whenever it changes:
--   menu        a UI-only screen is up (start, title, pause, ...) or no mech is piloted
--   cinematic   a mission cinematic is playing
--   battlegrid  the battle grid (view target is the battle grid pawn)
--   radial      the command wheel is open in the cockpit
--   piloting    otherwise
-- See ../../../../FINDINGS.md ("UI modes"). Runs on the game thread: reading UObjects
-- from LoopAsync crashes, and KelLayerWidget.GetTopActiveScreen crashes when nothing is up.
local last = ""

local function write_state(st)
    if st == last then return end
    last = st
    local f = io.open("steam_input_state.txt", "w")
    if f then f:write(st .. "\n"); f:close() end
    print("[SteamInputState] " .. st .. "\n")
end

-- FindAllOf walks the whole object array (slow, and on every call when
-- UE4SS's hash lookups are off), so found objects are kept while valid, and a class that
-- isn't there yet is looked for again only every RETRY ticks.
local RETRY, tick = 20, 0
local found, missed = {}, {}

local function all_live(cls)
    local out = {}
    for _, o in ipairs(FindAllOf(cls) or {}) do
        if o:IsValid() and not o:GetFullName():find("Default__") then out[#out + 1] = o end
    end
    return out
end

-- Every live instance of cls (cached; rescanned when one dies or none were found a while ago).
local function lives(cls)
    local list = found[cls]
    if list then
        local ok = #list > 0
        for _, o in ipairs(list) do if not o:IsValid() then ok = false end end
        if ok then return list end
        if #list == 0 and tick - (missed[cls] or -RETRY) < RETRY then return list end
    end
    list = all_live(cls)
    found[cls] = list
    if #list == 0 then missed[cls] = tick end
    return list
end

local function live(cls) return lives(cls)[1] end

-- Screens shown on the KelScreensSubSystem's layers: { {name=, mode=EKelScreenInputMode} }
local function screens()
    local sub = live("KelScreensSubSystem")
    local root = sub and sub.RootLayerWidget
    if not root or not root:IsValid() then return nil end
    local out = {}
    for i = 1, root.Layers:GetArrayNum() do
        local panel = root.Layers[i].Widget
        if panel and panel:IsValid() then
            for c = 0, panel:GetChildrenCount() - 1 do
                local w = panel:GetChildAt(c)
                if w and w:IsValid() then
                    out[#out + 1] = { name = w:GetClass():GetFName():ToString(), mode = w.InputMode or -1 }
                end
            end
        end
    end
    return out
end

local function wheel_open()
    for _, w in ipairs(lives("RadialMenuWidget_C")) do
        if w:IsValid() and w.bSelectionWheelVisible then return true end
    end
    return false
end

local function game_state()
    local shown = screens()
    if not shown then return "menu" end
    local cinematic = false
    for _, s in ipairs(shown) do
        if s.mode == 1 then return "menu" end -- EKelScreenInputMode::UIOnly
        if s.name:find("Cinematic") then cinematic = true end
    end
    if cinematic then return "cinematic" end
    local pc = live("KelPlayerController_C")
    local view = pc and pc:GetViewTarget()
    local vn = view and view:IsValid() and view:GetClass():GetFName():ToString() or ""
    if vn:find("Battlegrid") then return "battlegrid" end
    if not vn:find("Mech") then return "menu" end -- front end, hangar
    if wheel_open() then return "radial" end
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
    local pc = live("KelPlayerController_C")
    local pawn = pc and pc.Pawn
    local key = (pawn and pawn:IsValid()) and pawn:GetAddress() or 0
    if key == bound_pawn then return end
    bound_pawn = key
    local f = io.open("steam_input_bind.tmp", "w")
    if not f then return end
    if key ~= 0 then
        for _, c in ipairs({ pc.InputComponent, pawn.InputComponent }) do
            if c and c:IsValid() then f:write(string.format("comp %x\n", c:GetAddress())) end
        end
        f:write(string.format("obj %x\nobj %x\n", pc:GetAddress(), pawn:GetAddress()))
        local pn = pawn:GetFName():ToString() .. "."
        for _, h in ipairs(all_live("MWMechInputHandler")) do -- once per mech
            if h:GetFullName():find(pn, 1, true) then f:write(string.format("obj %x\n", h:GetAddress())) end
        end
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
