Rivet Cli
# Context
Rivet is a tool cli, that stored skills,rules,hooks,agents,scripts and import the same for folder internals of project
.claude
.agents

# Goal 
Create cli(command interface line) for 
# techstack
- clap
- ratatui
- git
- Indicatif 
- Git2

````bash
root-project/
│
├── config.toml
│
├── globals/
│   ├── skills/
│   ├── agents/
│   ├── rules/
│   ├── hooks/
│   └── scripts/
│   └── settings/
│
├── spaces/
│   │
│   ├── backend/
│   │   ├── space.yml
│   │   ├── skills/
│   │   ├── agents/
│   │   ├── rules/
│   │   ├── hooks/
│   │   └── scripts/
│    └── settings/
│   │
│   ├── frontend/
│   │   ├── space.yml
│   │   ├── skills/
│   │   ├── agents/
│   │   ├── rules/
│   │   ├── hooks/
│   │   └── scripts/
│   │
│   └── devops/
│       ├── space.yml
│       ├── skills/
│       ├── agents/
│       ├── rules/
│       ├── hooks/
│       └── scripts/
│
└── workspaces/
    │
    ├── workspace-1/
    │   ├── workspace.yml
    │   │
    │   ├── space-1/
    │   │   ├── space.yml
    │   │   ├── skills/
    │   │   ├── agents/
    │   │   ├── rules/
    │   │   ├── hooks/
    │   │   └── scripts/
    │   │
    │   └── space-2/
    │       ├── space.yml
    │       ├── skills/
    │       ├── agents/
    │       ├── rules/
    │       ├── hooks/
    │       └── scripts/
    │
    ├── workspace-2/
    │   ├── workspace.yml
    │   │
    │   ├── space-1/
    │   │   ├── space.yml
    │   │   ├── skills/
    │   │   ├── agents/
    │   │   ├── rules/
    │   │   ├── hooks/
    │   │   └── scripts/
    │   │
    │   └── space-2/
    │       ├── space.yml
    │       ├── skills/
    │       ├── agents/
    │       ├── rules/
    │       ├── hooks/
    │       └── scripts/
    │
    └── workspace-3/
        ├── workspace.yml
        │
        └── space-1/
            ├── space.yml
            ├── skills/
            ├── agents/
            ├── rules/
            ├── hooks/
            └── scripts/
````
# rivert configure
| Command              | Description                                                                                       |
|----------------------|---------------------------------------------------------------------------------------------------|
| rivet configure | |

1. create folder .rivet-config
- in the .rivet-config create setup-config.yml
```
rivet:
    projects: ["projectp-1","projectp-2","projectp-3"] // multiples projects
```

# rivert init
| Command              | Description                                                                                       |
|----------------------|---------------------------------------------------------------------------------------------------|
| rivet init          | create folder root project |
1. create global folders
- global folder agents
- global folder skills
- global folder rules
- global folder hooks
- global folder scripts
- global folder spaces
- global folder workspaces`
2. register root-project
- register config.



# rivet space create
| Command              | Description                                                                                       |
|----------------------|---------------------------------------------------------------------------------------------------|
| rivet space create  | create folder in the root project|
| rivet space list  | create folder in the root project|
````bash
├── spaces/
│   │
│   ├── backend/
│   │   ├── space.yml
│   │   ├── skills/
│   │   ├── agents/
│   │   ├── rules/
│   │   ├── hooks/
│   │   └── scripts/
│   │
│   ├── frontend/
│   │   ├── space.yml
│   │   ├── skills/
│   │   ├── agents/
│   │   ├── rules/
│   │   ├── hooks/
│   │   └── scripts/
│   │
│   └── devops/
│       ├── space.yml
│       ├── skills/
│       ├── agents/
│       ├── rules/
│       ├── hooks/
│       └── scripts/
│
````

# rivet workspace
| Command              | Description                                                                                       |
|----------------------|---------------------------------------------------------------------------------------------------|
| rivet workspace create      | create workspace in the area workspace                                |
| rivet workspace list           *| list workspace|
| rivet workspace select| select workspace               |
| rivet workspace exit| mode global                |

 1. rivet workspace create
    - awnser the workaspace name
    - create folder workspace name
 2. rivet workspace select 
    - select workspace
    - rivet space create only workspace have selected*
 3. rivet workspace exit

```bash
└── workspaces/
    │
    ├── workspace-1/
    │   ├── workspace.yml
    │   │
    │   ├── space-1/
    │   │   ├── space.yml
    │   │   ├── skills/
    │   │   ├── agents/
    │   │   ├── rules/
    │   │   ├── hooks/
    │   │   └── scripts/
    │   │
    │   └── space-2/
    │       ├── space.yml
    │       ├── skills/
    │       ├── agents/
    │       ├── rules/
    │       ├── hooks/
    │       └── scripts/
    │
    ├── workspace-2/
    │   ├── workspace.yml
    │   │
    │   ├── space-1/
    │   │   ├── space.yml
    │   │   ├── skills/
    │   │   ├── agents/
    │   │   ├── rules/
    │   │   ├── hooks/
    │   │   └── scripts/
    │   │
    │   └── space-2/
    │       ├── space.yml
    │       ├── skills/
    │       ├── agents/
    │       ├── rules/
    │       ├── hooks/
    │       └── scripts/
    │
    └── workspace-3/
        ├── workspace.yml
        │
        └── space-1/
            ├── space.yml
            ├── skills/
            ├── agents/
            ├── rules/
            ├── hooks/
            └── scripts/
```

# rivet import
| Command              | Description                                                                                       |
|----------------------|---------------------------------------------------------------------------------------------------|
| rivet import         | Interactively import resources from the central repository into the current project using TUI.   |

1. before import
 - indetifier folder .claude .gemini and .codex if exist
 - verify structures where stay .skills,rules,hooks and settings file
 - 

 
- open tui for choose import 
- show global folders skills,rules,hooks,agents,scripts,settings
- show workspaces 

