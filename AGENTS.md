# Project workspace

Create new projects under `/mnt/onedata/projects/<project-name>`, regardless of the current working directory or the drive from which an agent starts.

Before creating a folder, check whether the requested project already exists there. Keep each project in its own descriptive directory. Keep generated build outputs and dependencies inside the relevant project unless its tooling uses a documented shared cache.

For existing projects, follow the project’s current location and its own `AGENTS.md` instructions. Do not relocate existing work as part of a task unless explicitly asked.
