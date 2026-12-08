-- Origami Fold - Architectural zero-overshoot crisp paper crease fold & settle
hl.curve("paperFold",  { type = "bezier", points = { {0.12, 0.98}, {0.22, 1.00} } })
hl.curve("creaseSlide",{ type = "bezier", points = { {0.18, 0.94}, {0.28, 1.00} } })
hl.curve("washiFade",  { type = "bezier", points = { {0.20, 0.00}, {0.20, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 2.5, bezier = "paperFold" })
hl.animation({ leaf = "windows",             enabled = true, speed = 2.7, bezier = "paperFold",   style = "slide" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.2, bezier = "creaseSlide", style = "popin 90%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 2.8, bezier = "creaseSlide", style = "slidevert" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.4, bezier = "paperFold",   style = "slide right" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.0, bezier = "creaseSlide", style = "slide left" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 1.8, bezier = "washiFade" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.5, bezier = "washiFade" })
