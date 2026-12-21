export const cleaner = {
  "name": "AnythingCleaner",
  "description": "Scan to see what can be freed, then clean. Only cache and temp folders are touched; your documents are protected.",
  "presets": [
    {
      "name": "Safe",
      "tasks": [
        "temp",
        "thumbs",
        "crash",
        "dns"
      ]
    },
    {
      "name": "Balanced",
      "tasks": [
        "temp",
        "thumbs",
        "iconcache",
        "crash",
        "logs",
        "dns",
        "shader",
        "chrome",
        "edge",
        "firefox",
        "brave"
      ]
    },
    {
      "name": "Gaming",
      "tasks": [
        "temp",
        "thumbs",
        "shader",
        "nvidia",
        "amd",
        "steam",
        "discord",
        "dns"
      ]
    },
    {
      "name": "Privacy",
      "tasks": [
        "recent",
        "chrome",
        "edge",
        "firefox",
        "brave",
        "dns",
        "thumbs",
        "crash",
        "activity10",
        "widgets11"
      ]
    },
    {
      "name": "Deep",
      "tasks": [
        "temp",
        "prefetch",
        "thumbs",
        "iconcache",
        "crash",
        "logs",
        "recycle",
        "dns",
        "wu",
        "do",
        "dism",
        "chrome",
        "edge",
        "firefox",
        "brave",
        "shader",
        "nvidia",
        "amd",
        "steam",
        "discord",
        "recent",
        "activity10",
        "widgets11"
      ]
    },
    {
      "name": "Everything",
      "tasks": [
        "temp",
        "prefetch",
        "thumbs",
        "iconcache",
        "crash",
        "logs",
        "recycle",
        "dns",
        "wu",
        "do",
        "dism",
        "chrome",
        "edge",
        "firefox",
        "brave",
        "shader",
        "nvidia",
        "amd",
        "steam",
        "discord",
        "recent",
        "activity10",
        "widgets11",
        "eventlogs"
      ]
    }
  ],
  "tasks": [
    {
      "id": "temp",
      "name": "Temporary files",
      "description": "User and Windows temp folders",
      "group": "System",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 1400000000
    },
    {
      "id": "prefetch",
      "name": "Prefetch",
      "description": "Windows prefetch files (apps rebuild them on next launch)",
      "group": "System",
      "admin": true,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 38000000
    },
    {
      "id": "thumbs",
      "name": "Thumbnail cache",
      "description": "Explorer picture and video thumbnails",
      "group": "System",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 210000000
    },
    {
      "id": "iconcache",
      "name": "Icon cache",
      "description": "Cached shell icons",
      "group": "System",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 12000000
    },
    {
      "id": "crash",
      "name": "Crash dumps and error reports",
      "description": "Crash dumps, minidumps and Windows Error Reporting data",
      "group": "System",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 460000000
    },
    {
      "id": "logs",
      "name": "Windows log files",
      "description": "CBS and DISM servicing logs",
      "group": "System",
      "admin": true,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 84000000
    },
    {
      "id": "recycle",
      "name": "Recycle Bin",
      "description": "Permanently empties the Recycle Bin on all drives",
      "group": "System",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 320000000
    },
    {
      "id": "dns",
      "name": "DNS cache",
      "description": "Flushes the DNS resolver cache",
      "group": "System",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 0
    },
    {
      "id": "wu",
      "name": "Windows Update download cache",
      "description": "Downloaded update files that are already installed",
      "group": "Windows Update",
      "admin": true,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 2100000000
    },
    {
      "id": "do",
      "name": "Delivery Optimization cache",
      "description": "Files shared by the Windows update delivery service",
      "group": "Windows Update",
      "admin": true,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 640000000
    },
    {
      "id": "dism",
      "name": "Component store cleanup",
      "description": "Runs DISM StartComponentCleanup (can take several minutes)",
      "group": "Windows Update",
      "admin": true,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 0
    },
    {
      "id": "chrome",
      "name": "Google Chrome cache",
      "description": "Cache, code cache and GPU cache of every profile",
      "group": "Browsers",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 780000000
    },
    {
      "id": "edge",
      "name": "Microsoft Edge cache",
      "description": "Cache, code cache and GPU cache of every profile",
      "group": "Browsers",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 410000000
    },
    {
      "id": "firefox",
      "name": "Firefox cache",
      "description": "Disk cache of every Firefox profile",
      "group": "Browsers",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 190000000
    },
    {
      "id": "brave",
      "name": "Brave cache",
      "description": "Cache, code cache and GPU cache of every profile",
      "group": "Browsers",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 95000000
    },
    {
      "id": "shader",
      "name": "DirectX shader cache",
      "description": "Compiled shaders, rebuilt automatically by games",
      "group": "Gaming and graphics",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 520000000
    },
    {
      "id": "nvidia",
      "name": "NVIDIA shader cache",
      "description": "DirectX, OpenGL and driver caches",
      "group": "Gaming and graphics",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 260000000
    },
    {
      "id": "amd",
      "name": "AMD shader cache",
      "description": "DirectX and OpenGL shader caches",
      "group": "Gaming and graphics",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 0
    },
    {
      "id": "steam",
      "name": "Steam web cache",
      "description": "Steam client HTML cache",
      "group": "Gaming and graphics",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 330000000
    },
    {
      "id": "discord",
      "name": "Discord cache",
      "description": "Cache, code cache and GPU cache",
      "group": "Gaming and graphics",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 240000000
    },
    {
      "id": "recent",
      "name": "Recent files and jump lists",
      "description": "Recent items list and taskbar jump lists",
      "group": "Privacy",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 3000000
    },
    {
      "id": "activity10",
      "name": "Activity history (Windows 10)",
      "description": "Timeline and activity cache, only shown on Windows 10",
      "group": "Privacy",
      "admin": false,
      "minBuild": 0,
      "maxBuild": 21999,
      "bytes": 9000000
    },
    {
      "id": "widgets11",
      "name": "Widgets cache (Windows 11)",
      "description": "Widgets web experience cache, only shown on Windows 11",
      "group": "Privacy",
      "admin": false,
      "minBuild": 22000,
      "maxBuild": 0,
      "bytes": 48000000
    },
    {
      "id": "eventlogs",
      "name": "Windows event logs",
      "description": "Clears every Windows event log. This cannot be undone.",
      "group": "Advanced",
      "admin": true,
      "minBuild": 0,
      "maxBuild": 0,
      "bytes": 150000000
    }
  ]
};
