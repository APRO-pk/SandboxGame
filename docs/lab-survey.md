# Bahria lab hardware survey

Status: **not done yet.** The script is ready; it has to be run on the lab PCs.
The phase 0 gate needs this survey written up.

## How to run it

1. Copy `tools/lab-survey/survey.ps1` to a USB stick or a shared folder.
2. On each lab PC, open PowerShell (no admin needed) and run:

   ```
   powershell -ExecutionPolicy Bypass -File survey.ps1 -Lab "Physics lab 1" -Seat "A3"
   ```

3. Each run adds one row to `lab-survey-<lab>.csv` beside the script.
4. Send the CSV back. Do not commit it to the repository: it is ignored by git
   because it names school machines.

The script records the machine only: Windows version, CPU, RAM, GPU and driver,
screen size, Direct3D 12 and Vulkan libraries, WebView2 version, free disk,
whether the internet is reachable, whether the user is an admin, and whether a
per-user install folder is writable. It records no user names or files.

## What each answer decides

| Answer | Decides |
| --- | --- |
| Weakest CPU, RAM and GPU | The reference PC for every frame-rate and memory test |
| RAM under 4 GB on any PC | Whether the 4 GB floor in the plans holds |
| `d3d12_present`, `vulkan_present`, GPU driver age | Which wgpu backend to test first, and whether the GL fallback is needed |
| `webview2` missing or old | WebView2 install mode: `offlineInstaller` is set by default |
| `internet` = no | Offline installer and USB mission packs from day one |
| `user_is_admin` = no and `per_user_install` = yes | Ship the per-user NSIS installer |
| `per_user_install` = no | Agree an install day with the school's IT staff, or test a portable build |
| Screen sizes | The narrowest HUD layout and the pixel bench's whole-number scale |

## Results

| Lab | PCs | Weakest CPU | Least RAM | GPU | Windows | WebView2 | Internet | Installs allowed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| | | | | | | | | |

Reference PC for frame-rate tests: _not chosen yet_.
