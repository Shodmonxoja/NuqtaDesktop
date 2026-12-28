#!/usr/bin/env bash
set -euo pipefail

# registering the app
mkdir -p ~/.local/share/icons/hicolor/scalable/apps
cp resources/org.xoja_studio.NuqtaDesktop.svg ~/.local/share/icons/hicolor/scalable/apps
touch ~/.local/share/applications/org.xoja_studio.NuqtaDesktop.desktop

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
echo "[Desktop Entry]
Type=Application
Name=Nuqta Desktop
Exec=\"$SCRIPT_DIR/nuqta_desktop\" %f
Icon=org.xoja_studio.NuqtaDesktop
Terminal=false
Categories=Utilities
" > ~/.local/share/applications/org.xoja_studio.NuqtaDesktop.desktop

chmod +x "$SCRIPT_DIR/nuqta_desktop"
chmod +x ~/.local/share/applications/org.xoja_studio.NuqtaDesktop.desktop

detect_file_managers() {
  local found=()

  local -A bins=(
    [dolphin]="dolphin"
    [nautilus]="nautilus"
    [thunar]="thunar"
    [nemo]="nemo"
    [caja]="caja"
    [pcmanfm-qt]="pcmanfm-qt"
    [pcmanfm]="pcmanfm"
  )

  for name in "${!bins[@]}"; do
    if command -v "${bins[$name]}" >/dev/null 2>&1; then
      found+=("$name")
    fi
  done

  [[ -d "$HOME/.local/share/kio/servicemenus" ]] && found+=("dolphin-dir")
  [[ -d "$HOME/.local/share/nautilus-python/extensions" ]] && found+=("nautilus-py-dir")
  [[ -f "$HOME/.config/Thunar/uca.xml" ]] && found+=("thunar-cfg")

  printf '%s\n' "${found[@]}" | awk '!seen[$0]++'
}

default_fm() {
  if command -v xdg-mime >/dev/null 2>&1; then
    xdg-mime query default inode/directory 2>/dev/null || true
  fi
}

result=$(detect_file_managers)
if [[ "$result" == *"dolphin"* ]]; then
  echo "Adding a context menu for Dolphin"
  mkdir -p ~/.local/share/kio/servicemenus
  touch ~/.local/share/kio/servicemenus/org.xoja_studio.NuqtaDesktop.desktop
  echo "[Desktop Entry]
  Type=Service
  MimeType=application/octet-stream;
  Actions=runCustomTool
  X-KDE-Priority=TopLevel

  [Desktop Action runCustomTool]
  Name=Register the App with Nuqta Desktop
  Icon=org.xoja_studio.NuqtaDesktop
  Exec=\"$SCRIPT_DIR/nuqta_desktop\" %f" > ~/.local/share/kio/servicemenus/org.xoja_studio.NuqtaDesktop.desktop

  chmod +x ~/.local/share/kio/servicemenus/org.xoja_studio.NuqtaDesktop.desktop
fi

if [[ "$result" == *"nautilus"* ]]; then
  echo "Adding a context menu for Nautilus"
  mkdir -p ~/.local/share/nautilus/scripts
  touch "$HOME/.local/share/nautilus/scripts/Register app with Nuqta Desktop"
  echo "#!/usr/bin/env bash
    set -euo pipefail

    TARGET_BIN=\"$SCRIPT_DIR/nuqta_desktop\"

    paths=\"\${NAUTILUS_SCRIPT_SELECTED_FILE_PATHS:-}\"
    [[ -n \"\$paths\" ]] || exit 0

    IFS= read -r first_path <<< \"\$paths\"
    first_path=\"\${first_path%\$'\r'}\"
    if [[ -f \"\$first_path\" ]]; then
      \"\$TARGET_BIN\" \"\$first_path\"
    fi" > "$HOME/.local/share/nautilus/scripts/Register app with Nuqta Desktop"
  chmod +x "$HOME/.local/share/nautilus/scripts/Register app with Nuqta Desktop"
  echo "Nautilus must be restarted for context menu to appear"
  read -r -p "Restart now? [Y/n] " reply
  reply=${reply:-y}

  case "$reply" in
    [yY]|[yY][eE][sS])
      echo "Restarting Nautilus..."
      nautilus -qs
      ;;
    [nN]|[nN][oO])
      echo "Cancelled."
      ;;
    *)
      echo "Please answer yes or no."
      ;;
  esac
fi

if [[ "$result" == *"thunar"* ]]; then
  echo "Adding a context menu for Thunar"
  ACTION_NAME="Register app with Nuqta Desktop"
  ICON_PATH="org.xoja_studio.NuqtaDesktop"
  EXEC_PATH="$SCRIPT_DIR/nuqta_desktop"
  UNIQUE_ID="$(date +%s)-1"
  UCA_FILE="$HOME/.config/Thunar/uca.xml"

  mkdir -p "$(dirname "$UCA_FILE")"

  python3 thunar_uca_xml.py "$UCA_FILE" "$ACTION_NAME" "$ICON_PATH" "$EXEC_PATH" "$UNIQUE_ID"
  echo "Thunar must be restarted for context menu to appear"
  read -r -p "Restart now? [Y/n] " reply
  reply=${reply:-y}

  case "$reply" in
    [yY]|[yY][eE][sS])
      echo "Restarting Thunar..."
      thunar -q
      ;;
    [nN]|[nN][oO])
      echo "Cancelled."
      ;;
    *)
      echo "Please answer yes or no."
      ;;
  esac
fi

echo "Installation Complete"
