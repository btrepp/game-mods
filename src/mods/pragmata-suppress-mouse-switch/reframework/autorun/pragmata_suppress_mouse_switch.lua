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

-- true: log camera counters every 5 s (stick / gyro / both / blended frames).
local DEBUG = false

local TRUE, FALSE = sdk.to_ptr(1), sdk.to_ptr(0)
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

-- While GetDeviceList runs (in_list > 0) the field must stay mouse/keyboard: hooks
-- running on other threads meanwhile would otherwise set it back to pad for that
-- call, and the list it returns would shrink to the pad alone for that frame.
local in_list = 0
local function set_mode(v)
    if in_list > 0 and v ~= KBM then return end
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
-- Logs what the list holds whenever that changes (first 30 changes): a second pad in
-- it would be judged alongside the one holding a button.
local list_seen, list_logged = nil, 0
local function describe_list(retval)
    local ok, desc = pcall(function()
        local list = sdk.to_managed_object(retval)
        if list == nil then return "nil" end
        local n = list:call("get_Count")
        local names = {}
        for i = 0, n - 1 do
            local d = list:call("get_Item", i)
            names[#names + 1] = d and d:get_type_definition():get_full_name() or "nil"
        end
        return n .. ": " .. table.concat(names, ", ")
    end)
    return ok and desc or ("? " .. tostring(desc))
end
-- Gyro needs the mouse in the list, but with mouse and keyboard in it held buttons get
-- cancelled (hold A to upgrade failed ~45 of 50 times, A held steadily throughout). So
-- all devices only while the gameplay camera runs (updateInput within the last few
-- frames); menus get the game's own pad-only list. The list changes when a menu opens,
-- not during a hold. While a widened call runs the field stays mouse/keyboard (in_list).
local ALL_DEVICES = true
local frame, camera_frame = 0, -1000
re.on_frame(function() frame = frame + 1 end)
local widened, wide_seen, wide_logged = {}, nil, 0
local short_lists, last_report = 0, 0
for _, m in ipairs(methods("app.hid.DeviceSystem", "GetDeviceList")) do
    sdk.hook(m, function()
                    local wide = ALL_DEVICES and frame - camera_frame <= 5
                    table.insert(widened, wide)
                    if wide then in_list = in_list + 1; set_mode(KBM) end
                    if wide ~= wide_seen and wide_logged < 40 then
                        wide_seen = wide; wide_logged = wide_logged + 1
                        report("device list: " .. (wide and "all devices (gameplay camera)" or "game's own (no gameplay camera)"))
                    end
                end,
                function(retval)
                    if table.remove(widened) then
                        in_list = math.max(0, in_list - 1)
                        if in_list == 0 then set_mode(PAD) end
                        local ok, n = pcall(function() return sdk.to_managed_object(retval):call("get_Count") end)
                        if ok and n == 1 then short_lists = short_lists + 1 end
                        local now = os.time()
                        if short_lists > 0 and now - last_report > 10 then
                            report("pad-only device lists in the last 10 s: " .. short_lists)
                            short_lists, last_report = 0, now
                        end
                    end
                    if list_logged < 30 then
                        local d = describe_list(retval)
                        if d ~= list_seen then
                            list_seen = d; list_logged = list_logged + 1
                            report("device list " .. d)
                        end
                    end
                    return retval
                end)
end
report("GetDeviceList returns " .. (ALL_DEVICES and "all devices" or "the game's own list"))

-- Other camera readers (HUD, a special aim section) pick a mode per frame: the
-- game's "last input" mode stays PAD while a trigger is held (ADS), which would
-- hide the gyro. Right stick moving -> PAD, else mouse (gyro) moved -> mouse, else PAD.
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

-- During a stick pan the main camera takes the gamepad path and ignores the
-- mouse. Then, if the mouse (gyro) also moved, add the game's own mouse
-- updater's rotation on top. If that can't be done we're back to stick-only.
local mouse_update = methods("app.PlayerCameraController.CameraMouseInputUpdater", "update")[1]
local logged = 0

local function log_some(msg)
    if logged < 15 then
        logged = logged + 1
        report(msg)
    end
end

local function mouse_moved()
    local mouse = call_static("via.hid.Mouse", "get_MergedDevice")
    local ok, d = pcall(function() return mouse:call("get_DeltaPosition") end)
    return ok and d ~= nil and (d.x ~= 0 or d.y ~= 0)
end

local function mouse_rotation(cam)
    local mu, target, req = cam:get_field("_CameraMouseInputUpdater"), cam:get_field("FollowTarget"), cam:get_field("CurrentRequest")
    if not (mu and target and req and mouse_update) then
        log_some(string.format("blend skipped: mu=%s target=%s req=%s fn=%s", tostring(mu), tostring(target), tostring(req), tostring(mouse_update)))
        return nil
    end
    set_mode(KBM)
    local r = mouse_update:call(mu, target, req:read_byte(0x3d) ~= 0)
    set_mode(PAD)
    return r
end

-- `rot` is the camera's input rotation (via.vec3); returns rot + mouse rotation,
-- or nil when there's nothing to add.
local vec3_td = sdk.find_type_definition("via.vec3")

local function blended(cam, rot)
    local add = mouse_rotation(cam)
    if add == nil then
        log_some("blend: mouse updater returned nothing")
        return nil
    end
    if add.x == 0 and add.y == 0 and add.z == 0 then return nil end
    local out = ValueType.new(vec3_td)
    out.x, out.y, out.z = rot.x + add.x, rot.y + add.y, rot.z + add.z
    log_some(string.format("blend: stick (%.4f %.4f) + gyro (%.4f %.4f)", rot.x, rot.y, add.x, add.y))
    return out
end

-- One hook for the main camera: pick its path (stick wins), and when the stick
-- won but the gyro also moved, add the mouse rotation. Checked before the
-- camera runs; counters are logged every 5 s so a silent failure is visible.
local stats = { calls = 0, stick = 0, moved = 0, both = 0, blended = 0 }
local function stick_moving()
    local pad = call_static("via.hid.GamePad", "get_MergedDevice")
    local ok, axis = pcall(function() return pad:call("get_AxisR") end)
    return ok and axis ~= nil and (math.abs(axis.x) > STICK_THRESHOLD or math.abs(axis.y) > STICK_THRESHOLD)
end

local pending = nil  -- set by updateInput's pre-hook when stick and gyro both moved

-- The hook argument that is an instance of `type_name`. Methods returning a
-- struct (updateInput returns a via.vec3) take a hidden return pointer first,
-- which shifts `this` along, so look by type rather than position.
local function arg_of_type(args, type_name)
    for i = 1, 4 do
        local ok, obj = pcall(sdk.to_managed_object, args[i])
        if ok and obj ~= nil then
            local td = obj:get_type_definition()
            if td and td:get_full_name() == type_name then return obj, i end
        end
    end
    return nil
end

for _, m in ipairs(methods("app.PlayerCameraController", "updateInput")) do
    sdk.hook(m, function(args)
        local stick, moved = stick_moving(), mouse_moved()
        stats.calls = stats.calls + 1
        if stick then stats.stick = stats.stick + 1 end
        if moved then stats.moved = stats.moved + 1 end
        if stick and moved then stats.both = stats.both + 1 end
        set_mode((stick or not moved) and PAD or KBM)
        camera_frame = frame
        pending = nil
        if stick and moved then
            local cam, at = arg_of_type(args, "app.PlayerCameraController")
            if cam == nil then log_some("blend skipped: no PlayerCameraController among updateInput's args") end

            pending = cam
        end
    end, nil)
end

-- updateInput's result goes straight into updateCameraObjectRotation(this, &rot, dt).
-- Post-hooks on updateInput never run, so blend here: call it ourselves with
-- rot + gyro rotation and skip the original.
local rotate = methods("app.PlayerCameraController", "updateCameraObjectRotation")[1]
local inside = false
if rotate then
    sdk.hook(rotate, function(args)
        local cam = pending
        pending = nil
        set_mode(PAD)
        if inside or cam == nil then return end
        local this, at = arg_of_type(args, "app.PlayerCameraController")
        if this == nil or at == nil then log_some("blend skipped: no this in rotate's args") return end
        local ok, err = pcall(function()
            local rot = sdk.to_valuetype(args[at + 1], "via.vec3")
            local out = blended(cam, rot)
            if out == nil then return false end
            inside = true
            rotate:call(this, out, sdk.to_float(args[at + 2]))
            inside = false
            stats.blended = stats.blended + 1
            return true
        end)
        inside = false
        if not ok then log_some("blend error: " .. tostring(err)) return end
        if err == true then return sdk.PreHookResult.SKIP_ORIGINAL end
    end, nil)
end

local last_stats = os.clock()
re.on_frame(function()
    if DEBUG and os.clock() - last_stats > 5 and stats.calls > 0 then
        last_stats = os.clock()
        report(string.format("camera stats: calls=%d stick=%d gyro=%d both=%d blended=%d",
            stats.calls, stats.stick, stats.moved, stats.both, stats.blended))
    end
end)
report("main camera: stick pan + gyro blend (falls back to stick-only)")

-- Mouse and keyboard never count as "any key down". That check decides the
-- game's real input mode, so gyro jitter (including the controller vibrating
-- during a hold-to-confirm) briefly flipped it to mouse/keyboard, which raised a
-- UI refresh and could cancel the hold. Nothing needs that mode any more: the
-- camera picks stick vs gyro itself, and mouse movement still reaches it.
local is_kbm = {}
local announced_block = false
for _, m in ipairs(methods("app.hid.Device", "AnyKeyDown")) do
    sdk.hook(m, function(args)
        -- Returns a bool (no hidden return pointer), so `this` is args[2]; the
        -- device may be a subclass of app.hid.Device, so don't match by type name.
        local ok, dev = pcall(sdk.to_managed_object, args[2])
        if not ok then dev = nil end
        local kbm = false
        if dev then
            local okm, mouse = pcall(function() return dev:call("get_IsMouseDevice") end)
            local okk, keys = pcall(function() return dev:call("get_IsKeyboardDevice") end)
            kbm = (okm and mouse == true) or (okk and keys == true)
        end
        if kbm and not announced_block then
            announced_block = true
            report("first mouse/keyboard input ignored for the mode switch")
        end
        table.insert(is_kbm, kbm)
    end, function(retval)
        if table.remove(is_kbm) then return FALSE end
        return retval
    end)
end
report("mouse/keyboard never count as input for the mode switch")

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
