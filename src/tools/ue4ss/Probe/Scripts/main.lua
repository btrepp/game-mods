-- One-shot discovery:
--  1. once the first map loads, dump the game's reflected classes/functions
--     (ue4ss/CXXHeaderDump, ue4ss/UE4SS_ObjectDump.txt)
--  2. log every CommonInput input-type change, to see the gyro thrash in UE4SS.log
local dumped = false

RegisterInitGameStatePostHook(function()
    if dumped then return end
    dumped = true
    ExecuteWithDelay(10000, function()
        print("[Probe] generating SDK...\n")
        GenerateSDK()
        print("[Probe] dumping objects...\n")
        DumpAllObjects()
        print("[Probe] dump done\n")
    end)
end)

local TypeNames = { [0] = "MouseAndKeyboard", [1] = "Gamepad", [2] = "Touch" }
local last, changes = nil, 0

-- Game thread: reading UObjects from LoopAsync crashed the game.
LoopInGameThreadWithDelay(100, function()
    local ok, err = pcall(function()
        local sub = FindFirstOf("CommonInputSubsystem")
        if not sub or not sub:IsValid() then return end
        local t = sub.CurrentInputType
        if t ~= last then
            changes = changes + 1
            print(string.format("[Probe] input type -> %s (change #%d)\n", TypeNames[t] or tostring(t), changes))
            last = t
        end
    end)
    if not ok then print("[Probe] poll error: " .. tostring(err) .. "\n") return true end
    return false
end)
