-- Persistent Workspaces 1..10 (bound to PRIMARY_MONITOR only when explicitly set)
for w = 1, NUM_WPM do
    local rule = {
        workspace  = tostring(w),
        default    = (w == 1),
        persistent = true,
    }
    if PRIMARY_MONITOR and PRIMARY_MONITOR ~= "" then
        rule.monitor = PRIMARY_MONITOR
    end
    hl.workspace_rule(rule)
end
