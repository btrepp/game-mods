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

local function live(cls)
    for _, o in ipairs(FindAllOf(cls) or {}) do
        if o:IsValid() and not o:GetFullName():find("Default__") then return o end
    end
end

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
    for _, w in ipairs(FindAllOf("RadialMenuWidget_C") or {}) do
        if w:IsValid() and not w:GetFullName():find("Default__") and w.bSelectionWheelVisible then return true end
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

LoopInGameThreadWithDelay(250, function()
    local ok, st = pcall(game_state)
    if ok then write_state(st) else print("[SteamInputState] " .. tostring(st) .. "\n") end
    return false
end)
write_state("menu")
