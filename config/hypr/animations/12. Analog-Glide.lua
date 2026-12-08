-- Analog Glide - Silky Hi-Fi capstan reel motor acceleration & damped velvet deceleration
hl.curve("reelGlide",  { type = "bezier", points = { {0.22, 1.00}, {0.36, 1.00} } })
hl.curve("tapeCue",    { type = "bezier", points = { {0.14, 1.05}, {0.30, 1.00} } })
hl.curve("warmFade",   { type = "bezier", points = { {0.25, 0.00}, {0.22, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 3.2, bezier = "reelGlide" })
hl.animation({ leaf = "windows",             enabled = true, speed = 3.4, bezier = "tapeCue",   style = "popin 82%" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.6, bezier = "reelGlide", style = "popin 86%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 3.5, bezier = "reelGlide", style = "slide" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.9, bezier = "tapeCue",   style = "slide bottom" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.4, bezier = "reelGlide", style = "slide bottom" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 2.2, bezier = "warmFade" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.9, bezier = "warmFade" })
