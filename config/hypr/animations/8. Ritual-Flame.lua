-- Ritual Flame - Ceremonial obsidian rise & crisp alchemical seal settle
hl.curve("obsidianRise", { type = "bezier", points = { {0.16, 1.00}, {0.30, 1.00} } })
hl.curve("emberFlicker", { type = "bezier", points = { {0.10, 1.06}, {0.24, 1.00} } })
hl.curve("sigilSeal",    { type = "bezier", points = { {0.22, 0.00}, {0.18, 1.00} } })

hl.animation({ leaf = "global",              enabled = true, speed = 2.9, bezier = "obsidianRise" })
hl.animation({ leaf = "windows",             enabled = true, speed = 3.1, bezier = "emberFlicker", style = "popin 84%" })
hl.animation({ leaf = "windowsOut",          enabled = true, speed = 2.4, bezier = "obsidianRise", style = "popin 88%" })
hl.animation({ leaf = "workspaces",          enabled = true, speed = 3.3, bezier = "obsidianRise", style = "slide" })
hl.animation({ leaf = "specialWorkspaceIn",  enabled = true, speed = 2.7, bezier = "emberFlicker", style = "slide top" })
hl.animation({ leaf = "specialWorkspaceOut", enabled = true, speed = 2.3, bezier = "obsidianRise", style = "slide bottom" })
hl.animation({ leaf = "fadeIn",              enabled = true, speed = 2.1, bezier = "sigilSeal" })
hl.animation({ leaf = "fadeOut",             enabled = true, speed = 1.8, bezier = "sigilSeal" })
