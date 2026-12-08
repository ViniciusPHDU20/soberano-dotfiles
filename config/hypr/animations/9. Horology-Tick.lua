-- Horology Tick - Precision mechanical escapement impulse & crisp brass detent settle
hl.curve("escapementSnap", { type = "bezier", points = { {0.14, 1.04}, {0.22, 1.00} } })
hl.curve("pendulumEase",   { type = "bezier", points = { {0.20, 0.96}, {0.32, 1.00} } })
hl.curve("dialFade",       { type = "bezier", points = { {0.24, 0.00}, {0.20, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 2.7, bezier = "pendulumEase" })
hl.animation({ leaf = "windows",             enabled = true, speed = 2.9, bezier = "escapementSnap", style = "popin 84%" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.2, bezier = "pendulumEase",   style = "popin 88%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 3.0, bezier = "escapementSnap", style = "slide" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.5, bezier = "escapementSnap", style = "slide top" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.1, bezier = "pendulumEase",   style = "slide bottom" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 1.9, bezier = "dialFade" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.6, bezier = "dialFade" })
