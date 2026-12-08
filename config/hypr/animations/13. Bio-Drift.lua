-- Bio Drift - Buoyant deep-sea organic luminescence ease with weightless fluid settle
hl.curve("abyssDrift", { type = "bezier", points = { {0.25, 0.92}, {0.38, 1.00} } })
hl.curve("jellyPulse", { type = "bezier", points = { {0.18, 1.08}, {0.34, 1.00} } })
hl.curve("causticFade",{ type = "bezier", points = { {0.28, 0.00}, {0.24, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 3.5, bezier = "abyssDrift" })
hl.animation({ leaf = "windows",             enabled = true, speed = 3.7, bezier = "jellyPulse", style = "popin 80%" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.9, bezier = "abyssDrift", style = "popin 85%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 3.8, bezier = "abyssDrift", style = "slidefade 18%" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 3.2, bezier = "jellyPulse", style = "slide top" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.6, bezier = "abyssDrift", style = "slide top" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 2.4, bezier = "causticFade" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 2.1, bezier = "causticFade" })
