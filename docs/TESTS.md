# Tests for the owner

## Milestone 1: app window, graphics card check, model download

### Get the installer
1. Open the RedVoice-ver-2 page on GitHub and click the **Actions** tab.
2. Click the newest **Build Windows installer** run with a green tick.
3. Scroll down to **Artifacts** and click **RedVoice-installer**. A zip file downloads.
4. Open the zip and double-click **RedVoice_0.1.0_x64-setup.exe**.
5. If Windows shows "Windows protected your PC", click **More info**, then **Run anyway**. (The app isn't signed yet.)
6. Click through the installer and tick **Run RedVoice** at the end.

### What to check
1. **The window:** dark, with a red logo and a sidebar (Home, Voices, Speak, Script, Subtitles, Settings).
2. **Graphics card:** on Home it says **Using AMD Radeon RX 9070 XT**, with a green dot and "16 GB of video memory".
3. Click **All devices found**. Your Radeon card is listed (and maybe the graphics built into the processor).
4. **Download the model:** next to **OmniVoice**, click **Download…**. A window shows the size (945 MB), where it comes from and the licence. Click **Download**.
5. A red bar fills, with the speed and the time left.
6. **Cancel test:** click **Cancel** halfway. Then click **Resume download…** and **Download**. It continues from where it stopped, not from zero.
7. When it finishes, the bar turns green for a short check, then it says **✓ Ready**.
8. Optional: download **Qwen3-TTS** the same way (2.37 GB). It's the model that allows commercial use.
9. Click **Script** in the sidebar: it says "coming soon". Press **Ctrl+1** to jump back to Home.
10. Click **Settings**, then **Open** next to "Log file". A folder opens with **redvoice.log**.

### If something goes wrong
Send a screenshot and the log file: `C:\Users\<you>\AppData\Local\RedVoice\logs\redvoice.log`. Settings › Log file › **Open** takes you there.
