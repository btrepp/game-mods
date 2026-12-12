-- PRAGMATA: suppress the controller <-> mouse/keyboard mode switch, so mouse input
-- (e.g. Steam Input gyro-to-mouse) drives the camera without leaving controller mode.
--
-- The game keeps one exclusive input mode in app.hid.DeviceSystem.HIDInputModeHash
-- (gamepad or mouse/keyboard), recomputed in DeviceSystem.update from the latest
-- input and read inline by ~25 functions. Gyro-to-mouse flips it to mouse/keyboard,
-- which swaps prompts and movement devices.
--
-- We let DeviceSystem.update see and compute the real mode, remember it, then pin
-- the field to gamepad for the rest of the frame. Only the camera functions get the
-- real mode back while they run, so they take the mouse (gyro) when it's the
-- latest input. See FINDINGS.md.
local function report(msg) log.info("[pragmata-input] " .. msg) end

local PAD = 0x9f6a16d6
local KBM = 0x8ed272f5
local FIELD = "HIDInputModeHash"

local device_system = nil  -- app.hid.DeviceSystem instance, captured from update()
local real_mode = PAD

local function methods(type_name, method_name)
    local td = sdk.find_type_definition(type_name)
    local out = {}
    if td == nil then report("missing type " .. type_name) return out end
    for _, m in ipairs(td:get_methods()) do
        if m:get_name() == method_name then table.insert(out, m) end
    end
    if #out == 0 then report("missing method " .. type_name .. "::" .. method_name) end
    return out
end

local function set_mode(v)
    if device_system then device_system:set_field(FIELD, v) end
end

-- DeviceSystem.update: give it the real mode in, take the real mode out, pin to pad.
for _, m in ipairs(methods("app.hid.DeviceSystem", "update")) do
    sdk.hook(m, function(args)
        device_system = device_system or sdk.to_managed_object(args[2])
        set_mode(real_mode)
    end, function(retval)
        if device_system then
            local v = device_system:get_field(FIELD) & 0xffffffff
            if v ~= real_mode and (v == PAD or v == KBM) then
                real_mode = v
            end
            set_mode(PAD)
        end
        return retval
    end)
end

-- Device list for the command system: in pad mode it holds only the active pad;
-- in mouse/keyboard mode it holds every device (pad included). Always take the
-- full list so mouse (gyro) commands are collected alongside the pad's.
for _, m in ipairs(methods("app.hid.DeviceSystem", "GetDeviceList")) do
    sdk.hook(m, function() set_mode(KBM) end,
                function(retval) set_mode(PAD) return retval end)
end
report("GetDeviceList returns all devices")

-- Camera readers pick their own mode each frame: the game's "last input" mode
-- stays PAD while a trigger is held (ADS), which would hide the gyro. Instead:
-- right stick moving -> PAD path, else mouse (gyro) moved -> mouse path, else PAD.
local STICK_THRESHOLD = 0.2

local function call_static(type_name, method)
    local ok, v = pcall(function() return sdk.find_type_definition(type_name):get_method(method):call(nil) end)
    return ok and v or nil
end

local camera_mode_frame, camera_mode = -1, PAD
local function pick_camera_mode()
    local pad = call_static("via.hid.GamePad", "get_MergedDevice")
    if pad then
        local ok, axis = pcall(function() return pad:call("get_AxisR") end)
        if ok and axis and (math.abs(axis.x) > STICK_THRESHOLD or math.abs(axis.y) > STICK_THRESHOLD) then
            return PAD
        end
    end
    local mouse = call_static("via.hid.Mouse", "get_MergedDevice")
    if mouse then
        local ok, d = pcall(function() return mouse:call("get_DeltaPosition") end)
        if ok and d and (d.x ~= 0 or d.y ~= 0) then return KBM end
    end
    return PAD
end

-- Recompute once per frame (the camera functions can run several times a frame).
re.on_frame(function() camera_mode_frame = -1 end)
local function camera_value()
    if camera_mode_frame == -1 then
        camera_mode = pick_camera_mode()
        camera_mode_frame = 0
    end
    return camera_mode
end

local camera_fns = {
    { "app.PlayerCameraController", "updateInput" },
    { "app.HudManager", "getCameraInputValue" },
    { "app.PlayerSpaceElevatorBattleAim", "updateInput" },
    { "app.PlayerSpaceElevatorBattleAim", "updateLockOnAssist" },
}
for _, f in ipairs(camera_fns) do
    for _, m in ipairs(methods(f[1], f[2])) do
        sdk.hook(m, function() set_mode(camera_value()) end,
                    function(retval) set_mode(PAD) return retval end)
    end
    report("camera picks stick/gyro in " .. f[1] .. "::" .. f[2])
end

-- No GUI mouse pointer from gyro movement.
for _, m in ipairs(methods("app.GuiMousePointer", "setVisiblePointer")) do
    sdk.hook(m, function() return sdk.PreHookResult.SKIP_ORIGINAL end, nil)
end

-- Log camera input source changes (first few).
local changes, last = 0, nil
re.on_frame(function()
    if camera_mode ~= last then
        changes = changes + 1
        if changes <= 20 then report("camera input -> " .. (camera_mode == PAD and "stick" or "gyro/mouse")) end
        last = camera_mode
    end
end)

report("loaded")
