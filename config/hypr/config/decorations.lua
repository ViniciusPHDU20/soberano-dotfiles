-- Decorations & Dynamic Matugen Borders & Gaps
pcall(require, "config.colors_dynamic")
pcall(require, "config.gaps_dynamic")

local active1  = DYNAMIC_ACTIVE_1 or CACHYLGREEN
local active2  = DYNAMIC_ACTIVE_2 or CACHYDGREEN
local inactive = DYNAMIC_INACTIVE or CACHYGRAY

local d_gaps_in       = DYNAMIC_GAPS_IN or 3
local d_gaps_out      = DYNAMIC_GAPS_OUT or 8
local d_rounding      = DYNAMIC_ROUNDING or 10
local d_border        = DYNAMIC_BORDER_SIZE or 2
local d_border_angle  = DYNAMIC_BORDER_ANGLE or 45
local d_inactive_op   = DYNAMIC_INACTIVE_OPACITY or 0.92
local d_blur_enabled  = true
if DYNAMIC_BLUR_ENABLED ~= nil then
    d_blur_enabled = DYNAMIC_BLUR_ENABLED
end
local d_blur_size     = DYNAMIC_BLUR_SIZE or 4
local d_blur_passes   = DYNAMIC_BLUR_PASSES or 2
local d_blur_xray     = false
if DYNAMIC_BLUR_XRAY ~= nil then
    d_blur_xray = DYNAMIC_BLUR_XRAY
end

-- Restore active screen shader if configured (supports adaptive Matugen cache & external Store .glsl)
local active_shader = ""
local home_dir = os.getenv("HOME") or ""
local cache_dir = os.getenv("XDG_CACHE_HOME") or (home_dir .. "/.cache")
local shader_file = io.open(home_dir .. "/.config/hypr/.current_shader", "r")
if shader_file then
    local s = shader_file:read("*l")
    shader_file:close()
    if s and s ~= "off" and s ~= "" then
        local rendered = cache_dir .. "/soberano_active_shader.frag"
        local rchk = io.open(rendered, "r")
        if rchk then
            rchk:close()
            active_shader = rendered
        else
            local p = (s:sub(1, 1) == "/") and s or (home_dir .. "/.config/hypr/shaders/" .. s .. ".frag")
            local check = io.open(p, "r")
            if check then
                check:close()
                active_shader = p
            end
        end
    end
end

hl.config({
    general = {
        gaps_in = d_gaps_in,
        gaps_out = d_gaps_out,
        border_size = d_border,
        extend_border_grab_area = 10,
        resize_on_border = true,
        col = {
            active_border = {
                colors = { active1, active2 },
                angle = d_border_angle,
            },
            inactive_border = inactive,
        },
    },
    group = {
        col = {
            border_active = active1,
            border_inactive = inactive,
            border_locked_active = active2,
            border_locked_inactive = inactive,
        },
        groupbar = {
            col = {
                active = active1,
                inactive = inactive,
                locked_active = active2,
                locked_inactive = inactive,
            },
        },
    },
    decoration = {
        screen_shader = active_shader,
        dim_special = 0.3,
        rounding = d_rounding,
        active_opacity = 1.0,
        inactive_opacity = d_inactive_op,
        fullscreen_opacity = 1.0,
        blur = {
            enabled = d_blur_enabled,
            size = d_blur_size,
            passes = d_blur_passes,
            new_optimizations = true,
            xray = d_blur_xray,
            special = false,
        },
    },
})
