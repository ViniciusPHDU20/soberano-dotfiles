-- Sonar Sweep - Crisp damped tactical hydrophone ping & rapid lock deceleration
hl.curve("sonarPing",  { type = "bezier", points = { {0.06, 0.96}, {0.18, 1.00} } })
hl.curve("scopeLock",  { type = "bezier", points = { {0.10, 1.00}, {0.26, 1.00} } })
hl.curve("phosphor",   { type = "bezier", points = { {0.16, 0.00}, {0.16, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 2.6, bezier = "scopeLock" })
hl.animation({ leaf = "windows",             enabled = true, speed = 2.8, bezier = "sonarPing", style = "popin 86%" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.1, bezier = "scopeLock", style = "popin 90%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 2.9, bezier = "sonarPing", style = "slide" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.4, bezier = "sonarPing", style = "slide top" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.0, bezier = "scopeLock", style = "slide bottom" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 1.8, bezier = "phosphor" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.5, bezier = "phosphor" })
