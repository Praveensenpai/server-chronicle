<div align="center">

# server-chronicle

**A lightweight activity logger, battery backup monitor, and live dashboard for Linux home servers.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/server-chronicle/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=ubuntu&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/server-chronicle/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/server-chronicle?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/battery-warning.svg?color=%23a6e3a1" width="16" height="16" /> | **Battery Backup Tracking** | Detects power outages and tracks real charge and drain speeds. |
| <img src="https://api.iconify.design/lucide/activity.svg?color=%2389b4fa" width="16" height="16" /> | **Live Dashboard** | Shows CPU, temps, fan speed, Docker containers, and top apps smoothly. |
| <img src="https://api.iconify.design/lucide/shield.svg?color=%23f9e2af" width="16" height="16" /> | **Login History** | Keeps track of active SSH sessions and recent connections. |
| <img src="https://api.iconify.design/lucide/file-text.svg?color=%23cba6f7" width="16" height="16" /> | **One-Key Summary Export** | Press `e` to copy a clean daily report ready to paste anywhere. |
| <img src="https://api.iconify.design/lucide/feather.svg?color=%23a6e3a1" width="16" height="16" /> | **Quiet Background Service** | Runs continuously using under 2 MB of memory. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/server-chronicle/main/remote-install.sh | bash
```

Update anytime:

```bash
server-chronicle update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/server-chronicle.git
cd server-chronicle && cargo build --release
install -Dm 755 target/release/server-chronicle ~/.local/bin/server-chronicle
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
server-chronicle                  # Open live dashboard
server-chronicle battery          # Quick battery backup summary
server-chronicle install-service  # Enable background logging
server-chronicle export           # Print today's summary report
```

Keys inside the dashboard: `Tab` switch views, `1-3` jump directly, `/` search log, `e` export, `q` quit.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
