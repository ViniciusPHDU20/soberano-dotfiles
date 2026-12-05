-- Plotter Draft - Mechanical parallel-rule slide & zero-overshoot magnetic detent
hl.curve("plotterSlew", { type = "bezier", points = { {0.10, 0.90}, {0.16, 1.00} } })
hl.curve("draftDetent", { type = "bezier", points = { {0.06, 0.96}, {0.12, 1.00} } })
hl.curve("penLift",     { type = "bezier", points = { {0.20, 0.00}, {0.20, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 2.6, bezier = "plotterSlew" })
hl.animation({ leaf = "windows",             enabled = true, speed = 2.8, bezier = "draftDetent", style = "slide" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.2, bezier = "plotterSlew", style = "slide" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 3.2, bezier = "draftDetent", style = "slidevert" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.4, bezier = "draftDetent", style = "slide top" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.2, bezier = "plotterSlew", style = "slide bottom" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 1.8, bezier = "penLift" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.6, bezier = "penLift" })
