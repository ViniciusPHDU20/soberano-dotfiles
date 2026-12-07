-- Portal Warp - Interdimensional breach pop-in with slight quantum elasticity
hl.curve("portalBreach", { type = "bezier", points = { {0.12, 1.12}, {0.24, 1.00} } })
hl.curve("wormholeSnap", { type = "bezier", points = { {0.07, 0.95}, {0.16, 1.00} } })
hl.curve("plasmaFade",   { type = "bezier", points = { {0.18, 0.00}, {0.20, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 2.8, bezier = "wormholeSnap" })
hl.animation({ leaf = "windows",             enabled = true, speed = 3.0, bezier = "portalBreach", style = "popin 78%" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.3, bezier = "wormholeSnap", style = "popin 82%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 3.1, bezier = "portalBreach", style = "slide" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.6, bezier = "portalBreach", style = "slide top" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.2, bezier = "wormholeSnap", style = "slide bottom" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 1.9, bezier = "plasmaFade" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.6, bezier = "plasmaFade" })
