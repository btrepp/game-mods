-- HudContrast: make the MechWarriorVR cockpit HUD readable on bright maps (snow, fog).
--
-- MechWarriorVR draws its HUD on WidgetComponents (VR_*Crosshair_C) about 506 m
-- ahead, with an additive material that ignores depth. Additive light can't
-- darken, so on snow the text washes out, and text outlines don't show.
-- This swaps in the base game's own cockpit-HUD widget material, MechHUD_MTL:
-- plain translucent (real alpha, so black outlines show) and, like
-- MechWarriorVR's, drawn without depth test, so the panels stay where they are
-- and terrain never hides them. (The engine's Widget3DPassThrough_Translucent
-- does depth test: at 506 m any hill covered the HUD.) Every TextBlock gets an
-- outline. Crosshairs and icons are Images, which have no outline: each is
-- wrapped in an Overlay with black copies offset around it, kept in sync.

local OUTLINE = 2
local MATERIAL = "/Game/UI/Mech/Textures/MechHUD_MTL.MechHUD_MTL"
local TRANSLUCENT = 2            -- EWidgetBlendMode::Transparent

local function hud_name(w)
    local ok, uw = pcall(function() return w:GetUserWidgetObject() end)
    if not ok or not uw or not uw:IsValid() then return nil end
    local n = uw:GetClass():GetFName():ToString()
    return n:match("^VR_.*Crosshair_C$") and n or nil
end

local material
local function translucent()
    if not (material and material:IsValid()) then
        material = StaticFindObject(MATERIAL)
        if not (material and material:IsValid()) then material = LoadAsset(MATERIAL) end
    end
    return material and material:IsValid() and material or nil
end

-- Idempotent: a panel already on the material is left alone.
local function fix_panel(w)
    local m = translucent()
    if not m then return false end
    local cur = w:GetMaterial(0)
    if cur and cur:IsValid() and cur:GetAddress() == m:GetAddress() then return false end
    w.BlendMode = TRANSLUCENT
    w:SetMaterial(0, m)
    return true
end

local function fix_text(t)
    local f = t.Font
    if f.OutlineSettings.OutlineSize >= OUTLINE then return false end
    f.OutlineSettings.OutlineSize = OUTLINE
    f.OutlineSettings.OutlineColor = { R = 0, G = 0, B = 0, A = 1 }
    t:SetFont(f)
    return true
end

-- What to outline, by HUD widget class, as property paths from the widget.
-- An Image is outlined directly; a WidgetSwitcher is wrapped whole and the
-- shadows follow its active child; a nested UserWidget is wrapped whole and the
-- shadows follow its root Image. Not the weapon-group "ready" squares: their
-- Image stretches to whatever its slot gives it, and re-parenting them turned the
-- three squares into one bar.
local SHADOWED = {
    VR_ArmsCrosshair_C = { "ArmsCrosshair" },
    VR_ArmsTargetCrosshair_C = { "ArmsTargetCrosshair" },
    VR_HeadCrosshair_C = { "HeadCrosshair" },
    VR_TorsoCrosshair_C = { "CrosshairSwitcher", "HeatIcon", "JumpJetIcon", "MASCIcon", "SpeedIcon",
        "TargetSpeedIcon", "VR_TorsoTwistDial.Ring", "VR_TorsoTwistDial.LegHeading",
        "VR_TorsoTwistDial.LeftBumper", "VR_TorsoTwistDial.RightBumper" },
}
local OFFSETS = { { 2, 0 }, { -2, 0 }, { 0, 2 }, { 0, -2 }, { 1.5, 1.5 }, { -1.5, 1.5 }, { 1.5, -1.5 }, { -1.5, -1.5 } }
local SLOT_FIELDS = { "Padding", "HorizontalAlignment", "VerticalAlignment", "Size" }
local FILL, HIT_TEST_INVISIBLE, COLLAPSED = 3, 3, 1

local class = {}
local function umg(n)
    if not (class[n] and class[n]:IsValid()) then class[n] = StaticFindObject("/Script/UMG." .. n) end
    return class[n]
end

-- Copy slot layout out by value: struct fields read from UE4SS point into the
-- slot itself, which ClearChildren frees.
local STRUCT_FIELDS = {
    Padding = { "Left", "Top", "Right", "Bottom" },
    Size = { "SizeRule", "Value" },
}
local function read_slot(sl)
    local t = {}
    for _, k in ipairs(SLOT_FIELDS) do
        pcall(function()
            local v = sl[k]
            if STRUCT_FIELDS[k] then
                local c = {}
                for _, f in ipairs(STRUCT_FIELDS[k]) do c[f] = v[f] end
                v = c
            end
            t[k] = v
        end)
    end
    return t
end
local function write_slot(sl, t)
    for k, v in pairs(t) do pcall(function() sl[k] = v end) end
end
local function same(a, b) return a:GetAddress() == b:GetAddress() end

-- Replace x in its parent by an Overlay of [shadows..., x], keeping sibling order and x's slot layout.
local function wrap(x, tree)
    local p = x:GetParent()
    if not (p and p:IsValid()) then return nil end
    local kids = {}
    for i = 0, p:GetChildrenCount() - 1 do
        local c = p:GetChildAt(i)
        kids[#kids + 1] = { w = c, slot = read_slot(c.Slot) }
    end
    local ov = StaticConstructObject(umg("Overlay"), tree)
    local shadows = {}
    for i = 1, #OFFSETS do
        local sh = StaticConstructObject(umg("Image"), tree)
        local sl = ov:AddChild(sh)
        sl.HorizontalAlignment, sl.VerticalAlignment = FILL, FILL
        sh:SetRenderTranslation({ X = OFFSETS[i][1], Y = OFFSETS[i][2] })
        sh:SetVisibility(COLLAPSED)
        shadows[i] = sh
    end
    p:ClearChildren()
    for _, k in ipairs(kids) do
        if same(k.w, x) then
            local sl = ov:AddChild(x)
            sl.HorizontalAlignment, sl.VerticalAlignment = FILL, FILL
            write_slot(p:AddChild(ov), k.slot)
        else
            write_slot(p:AddChild(k.w), k.slot)
        end
    end
    return shadows
end

local groups = {}   -- { target, shadows, last = {} }
local wrapped = {}  -- target address -> true

local function image(w)
    return (w and w:IsValid() and w:IsA(umg("Image"))) and w or nil
end

local function source(g)
    local t = g.target
    if t:IsA(umg("WidgetSwitcher")) then return image(t:GetActiveWidget()) end
    if t:IsA(umg("UserWidget")) then return image(t.WidgetTree.RootWidget) end
    return t
end

local function sync(g)
    local src = source(g)
    local show = src ~= nil and src:IsVisible() and g.target:IsVisible()
    local last = g.last
    if not show then
        if last.show ~= false then
            for _, sh in ipairs(g.shadows) do sh:SetVisibility(COLLAPSED) end
            last.show = false
        end
        return
    end
    local brush = src.Brush
    local res = brush.ResourceObject
    local want = g.target:GetDesiredSize()
    local key = string.format("%s %.1f %.1f %.1f %.1f %.2f %.2f %s", res and res:IsValid() and res:GetAddress() or 0,
        brush.ImageSize.X, brush.ImageSize.Y, want.X, want.Y, src:GetRenderTransformAngle(), src.ColorAndOpacity.A, src:GetAddress())
    if last.show and last.key == key then return end
    local sl = src.Slot
    local align = (src ~= g.target and sl and sl:IsValid()) and read_slot(sl) or nil
    for _, sh in ipairs(g.shadows) do
        sh:SetBrush(brush)
        sh:SetColorAndOpacity({ R = 0, G = 0, B = 0, A = src.ColorAndOpacity.A })
        sh:SetRenderTransformAngle(src:GetRenderTransformAngle())
        if align then
            write_slot(sh.Slot, { HorizontalAlignment = align.HorizontalAlignment,
                VerticalAlignment = align.VerticalAlignment, Padding = align.Padding })
        else
            -- Filling the Overlay: report the target's size, not the brush's,
            -- so the shadows never grow the layout (weapon squares are 11 px of a bigger brush).
            sh:SetBrushSize({ X = want.X, Y = want.Y })
        end
        sh:SetVisibility(HIT_TEST_INVISIBLE)
    end
    last.show, last.key = true, key
end

local function resolve(uw, path)
    local o = uw
    for part in path:gmatch("[^.]+") do
        local ok, v = pcall(function() return o[part] end)
        if not (ok and v and v:IsValid()) then return nil end
        o = v
    end
    return o
end

local function shadow_images(uw, cls)
    for _, path in ipairs(SHADOWED[cls] or {}) do
        local target = resolve(uw, path)
        if target and not wrapped[target:GetAddress()] then
            local tree = target:GetOuter()  -- the WidgetTree that owns it
            local sh = wrap(target, tree)
            if sh then
                wrapped[target:GetAddress()] = true
                groups[#groups + 1] = { target = target, shadows = sh, last = {} }
            end
        end
    end
end

local function pass()
    local hud, panels = false, 0
    for _, w in ipairs(FindAllOf("WidgetComponent") or {}) do
        local cls = w:IsValid() and hud_name(w)
        if cls then
            hud = true
            if fix_panel(w) then panels = panels + 1 end
            pcall(shadow_images, w:GetUserWidgetObject(), cls)
        end
    end
    if not hud then return end
    local texts = 0
    for _, t in ipairs(FindAllOf("TextBlock") or {}) do
        if t:IsValid() and t:GetFullName():find("Crosshair_C", 1, true) and fix_text(t) then
            texts = texts + 1
        end
    end
    if panels + texts == 0 then return end
    print(string.format("[HudContrast] %d panels, %d texts\n", panels, texts))
end

local function sync_all()
    local live = {}
    for _, g in ipairs(groups) do
        if g.target:IsValid() then
            live[#live + 1] = g
            pcall(sync, g)
        else
            wrapped[g.target:GetAddress()] = nil
        end
    end
    groups = live
end

-- Cheap polls: only widget property reads and writes, no gameplay calls.
-- Panels are rebuilt per mission; shadows follow their image within a few frames.
LoopInGameThreadWithDelay(2000, function() pcall(pass) end)
LoopInGameThreadWithDelay(30, function() pcall(sync_all) end)
