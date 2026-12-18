#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
SCRIPT_PATH="$SCRIPT_DIR/$(basename "${BASH_SOURCE[0]}")"
# shellcheck source=/dev/null
source "$SCRIPT_DIR/common.sh"

REPO_ROOT="$(sanjake_repo_root)"
sanjake_load_config "$REPO_ROOT"

DRY_RUN=0
RUN_SETUP=0
NO_TAIL=0
PRINT_ENV=0
PROFILE="release"
GAME_ARG=""
PASS_ARGS=()

usage() {
  cat <<'EOF'
Usage: linux/run.sh [options] [game_exe_or_dir] [-- extra sanjake args...]

Launch an Xbox Series title via sanjake.exe inside Proton (umu-run).

Options:
  --dry-run                Prepare without passing --execute to sanjake.exe
  --setup                  Run linux/setup.sh before launching
  --profile <name>         Binary profile: release (default), diag, or tracy
  --gpu <auto|nvidia|amd>  Override GPU vendor detection
  --no-tail                Do not stream play.log to stdout while running
  --print-env              Print resolved environment and command, then exit
  -h, --help               Show this help message
EOF
}

ORIG_ARGS=("$@")
while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --setup)
      RUN_SETUP=1
      shift
      ;;
    --profile)
      if [[ $# -lt 2 ]]; then
        printf 'error: --profile requires an argument.\n' >&2
        exit 1
      fi
      PROFILE="$2"
      shift 2
      ;;
    --gpu)
      if [[ $# -lt 2 ]]; then
        printf 'error: --gpu requires auto, nvidia, or amd.\n' >&2
        exit 1
      fi
      export SANJAKE_LINUX_GPU="$2"
      shift 2
      ;;
    --no-tail)
      NO_TAIL=1
      shift
      ;;
    --print-env)
      PRINT_ENV=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    --)
      shift
      PASS_ARGS+=("$@")
      break
      ;;
    -*)
      PASS_ARGS+=("$1")
      shift
      ;;
    *)
      if [[ -z "$GAME_ARG" ]]; then
        GAME_ARG="$1"
      else
        PASS_ARGS+=("$1")
      fi
      shift
      ;;
  esac
done

case "$PROFILE" in
  release|diag|tracy) ;;
  *)
    printf 'error: invalid profile "%s" (expected release, diag, or tracy).\n' "$PROFILE" >&2
    exit 1
    ;;
esac

if [[ "$RUN_SETUP" -eq 1 && "$PRINT_ENV" -eq 0 ]]; then
  "$SCRIPT_DIR/setup.sh"
fi

if [[ "$PRINT_ENV" -eq 0 ]] && ! command -v umu-run >/dev/null 2>&1; then
  sanjake_reexec_in_nix "$REPO_ROOT" "$SCRIPT_PATH" "${ORIG_ARGS[@]}" || true
  printf 'error: umu-run is required to launch sanjake under Proton.\n' >&2
  if [[ -f "$REPO_ROOT/flake.nix" ]]; then
    printf 'Install umu-launcher or run: nix develop "%s"\n' "$REPO_ROOT" >&2
  else
    printf 'Install umu-launcher.\n' >&2
  fi
  exit 1
fi

GAME_INPUT="${GAME_ARG:-${SANJAKE_GAME_EXE:-}}"
if [[ -z "$GAME_INPUT" ]]; then
  printf 'error: no game executable specified.\n' >&2
  printf 'Pass /path/to/game_scarlett_master.exe or set SANJAKE_GAME_EXE in ~/.config/sanjake/linux.env.\n' >&2
  exit 1
fi

if [[ -d "$GAME_INPUT" ]]; then
  if [[ -f "$GAME_INPUT/game_scarlett_master.exe" ]]; then
    GAME_EXE="$GAME_INPUT/game_scarlett_master.exe"
  elif [[ -f "$GAME_INPUT/game/game_scarlett_master.exe" ]]; then
    GAME_EXE="$GAME_INPUT/game/game_scarlett_master.exe"
  else
    printf 'error: could not find game_scarlett_master.exe inside directory "%s".\n' "$GAME_INPUT" >&2
    exit 1
  fi
else
  GAME_EXE="$GAME_INPUT"
fi

if [[ ! -f "$GAME_EXE" ]]; then
  printf 'error: game executable not found: %s\n' "$GAME_EXE" >&2
  exit 1
fi
GAME_EXE="$(sanjake_abspath "$GAME_EXE")"
GAME_DIR="$(dirname "$GAME_EXE")"

SANJAKE_EXE="$REPO_ROOT/target/x86_64-pc-windows-msvc/$PROFILE/sanjake.exe"
if [[ ! -f "$SANJAKE_EXE" && -f "$REPO_ROOT/bin/sanjake.exe" ]]; then
  # Release package layout: prebuilt binary beside the linux/ folder.
  SANJAKE_EXE="$REPO_ROOT/bin/sanjake.exe"
fi
if [[ ! -f "$SANJAKE_EXE" ]]; then
  printf 'error: sanjake.exe not found at %s\n' "$SANJAKE_EXE" >&2
  printf 'Build it first with: %s/build.sh%s, or use a release package (bin/sanjake.exe).\n' "$SCRIPT_DIR" "$([[ "$PROFILE" == "release" ]] || printf ' --%s' "$PROFILE")" >&2
  exit 1
fi

PROTON_DIR="$(sanjake_find_proton || true)"
if [[ -z "$PROTON_DIR" ]]; then
  printf 'error: no Steam Proton installation found. Set PROTONPATH=/path/to/proton.\n' >&2
  exit 1
fi

if [[ ! -f "$WINEPREFIX/pfx/system.reg" ]]; then
  printf 'warning: Proton prefix %s is not initialized yet; run %s/setup.sh first for best results.\n' "$WINEPREFIX" "$SCRIPT_DIR" >&2
elif sanjake_has_old_d3dcompiler; then
  printf 'warning: d3dcompiler_47.dll is an outdated 2013 version; run %s/setup.sh to update it for host ray tracing.\n' "$SCRIPT_DIR" >&2
elif ! sanjake_has_native_d3dcompiler; then
  printf 'warning: native d3dcompiler_47.dll is not installed in %s/pfx; host ray tracing will stay disabled until %s/setup.sh runs.\n' "$WINEPREFIX" "$SCRIPT_DIR" >&2
fi

if [[ -n "${SANJAKE_RESOLUTION:-}" ]]; then
  printf 'warning: SANJAKE_RESOLUTION=%s is set; Xbox Series X builds allocate a fixed 64 MiB 4K backbuffer arena and can assert on lower resolutions.\n' "$SANJAKE_RESOLUTION" >&2
fi

GPU_VENDOR="$(sanjake_detect_gpu)"
CPUS="$(nproc 2>/dev/null || echo 8)"
PRELOAD_DEFAULT="$(( (CPUS * 3) / 4 ))"
[[ "$PRELOAD_DEFAULT" -lt 4 ]] && PRELOAD_DEFAULT=4
[[ "$PRELOAD_DEFAULT" -gt 18 ]] && PRELOAD_DEFAULT=18

DSTORAGE_DEFAULT="$(( (CPUS * 2) / 3 ))"
[[ "$DSTORAGE_DEFAULT" -lt 4 ]] && DSTORAGE_DEFAULT=4
[[ "$DSTORAGE_DEFAULT" -gt 16 ]] && DSTORAGE_DEFAULT=16

export GAMEID="${GAMEID:-umu-default}"
export PROTONPATH="$PROTON_DIR"
# When SANJAKE_PIPELINE_BLOBS=0 (#732 RADV/RDNA2 workaround), avoid forcing
# vkd3d-proton's pipeline_library_app_cache unless the user set VKD3D_CONFIG.
_blobs_lower="${SANJAKE_PIPELINE_BLOBS:-1}"
_blobs_lower="${_blobs_lower,,}"
if [[ "$_blobs_lower" != "0" && "$_blobs_lower" != "off" ]]; then
  export VKD3D_CONFIG="${VKD3D_CONFIG:-pipeline_library_app_cache}"
fi

export SANJAKE_CACHE_DIR="${SANJAKE_CACHE_DIR:-$(sanjake_to_wine_path "$SANJAKE_LINUX_CACHE")}"
export SANJAKE_DATA_DIR="${SANJAKE_DATA_DIR:-$(sanjake_to_wine_path "$SANJAKE_LINUX_DATA/data")}"

SHADER_REPLACE_DIR="$REPO_ROOT/target/shader-replace"
if [[ ! -d "$SHADER_REPLACE_DIR" && -d "$REPO_ROOT/bin/shader-replace" ]]; then
  # Release package layout.
  SHADER_REPLACE_DIR="$REPO_ROOT/bin/shader-replace"
fi
if [[ -d "$SHADER_REPLACE_DIR" && -z "${SANJAKE_SHADER_REPLACE:-}" ]]; then
  export SANJAKE_SHADER_REPLACE
  SANJAKE_SHADER_REPLACE="$(sanjake_to_wine_path "$SHADER_REPLACE_DIR")"
fi

export SANJAKE_FRAME_RATE="${SANJAKE_FRAME_RATE:-60}"
# Leave SANJAKE_PRELOAD_THREADS unset unless the user chose one so sanjake's
# RAM- and UMA-aware worker cap protects 16 GB systems and handhelds (#456, #755).
export SANJAKE_DSTORAGE_WORKERS="${SANJAKE_DSTORAGE_WORKERS:-$DSTORAGE_DEFAULT}"
export SANJAKE_DSTORAGE_STAGING_MB="${SANJAKE_DSTORAGE_STAGING_MB:-128}"
export SANJAKE_DSTORAGE_CACHE_GB="${SANJAKE_DSTORAGE_CACHE_GB:-64}"

dlss_symlinks=()
case "$GPU_VENDOR" in
  nvidia)
    export PROTON_FORCE_NVAPI="${PROTON_FORCE_NVAPI:-1}"
    export VKD3D_FILTER_DEVICE_NAME="${VKD3D_FILTER_DEVICE_NAME:-NVIDIA}"
    export DXVK_FILTER_DEVICE_NAME="${DXVK_FILTER_DEVICE_NAME:-NVIDIA}"
    export __GL_SHADER_DISK_CACHE="${__GL_SHADER_DISK_CACHE:-1}"
    export __GL_SHADER_DISK_CACHE_SKIP_CLEANUP="${__GL_SHADER_DISK_CACHE_SKIP_CLEANUP:-1}"
    export __GL_SHADER_DISK_CACHE_PATH="${__GL_SHADER_DISK_CACHE_PATH:-$SANJAKE_LINUX_CACHE/gl-shader-cache}"

    if [[ -e "$SANJAKE_LINUX_DLSS_DIR/nvngx_dlss.dll" ]]; then
      export SANJAKE_DLSS_PATH="${SANJAKE_DLSS_PATH:-$(sanjake_to_wine_path "$SANJAKE_LINUX_DLSS_DIR")}"
      export SANJAKE_UPSCALER="${SANJAKE_UPSCALER:-dlss}"
      export SANJAKE_UPSCALER_SCALE="${SANJAKE_UPSCALER_SCALE:-balanced}"
      export SANJAKE_REFLEX="${SANJAKE_REFLEX:-boost}"
      dlss_symlinks+=("$SANJAKE_LINUX_DLSS_DIR/nvngx_dlss.dll")
      if [[ -e "$SANJAKE_LINUX_DLSS_DIR/nvngx_dlssg.dll" ]]; then
        export SANJAKE_FRAME_GENERATION="${SANJAKE_FRAME_GENERATION:-2x}"
        export SANJAKE_FRAME_GENERATOR="${SANJAKE_FRAME_GENERATOR:-dlss}"
        dlss_symlinks+=("$SANJAKE_LINUX_DLSS_DIR/nvngx_dlssg.dll")
      fi
      if [[ -e "$SANJAKE_LINUX_DLSS_DIR/nvngx_dlssd.dll" ]]; then
        dlss_symlinks+=("$SANJAKE_LINUX_DLSS_DIR/nvngx_dlssd.dll")
      fi
    fi
    ;;
  amd)
    export AMD_VULKAN_ICD="${AMD_VULKAN_ICD:-RADV}"
    # The glass prepass is left out for AMD's Windows compiler (amdxc64), which
    # RADV is not: keep it.
    export SANJAKE_AMD_GLASS_PREPASS="${SANJAKE_AMD_GLASS_PREPASS:-1}"
    # FSR 4 in place of FSR 3.1, when this Proton can (sanjake_proton_has_fsr4).
    if sanjake_proton_has_fsr4 "$PROTON_DIR"; then
      export PROTON_FSR4_UPGRADE="${PROTON_FSR4_UPGRADE:-1}"
    fi
    if [[ -z "${SANJAKE_FSR_PATH:-}" && -f "$SANJAKE_LINUX_FSR_DIR/amd_fidelityfx_loader_dx12.dll" ]]; then
      SANJAKE_FSR_PATH="$(sanjake_to_wine_path "$SANJAKE_LINUX_FSR_DIR")"
      export SANJAKE_FSR_PATH
    elif [[ -z "${SANJAKE_FSR_PATH:-}" && -f "$REPO_ROOT/bin/fsr/amd_fidelityfx_loader_dx12.dll" ]]; then
      # Release package: the DLLs it ships.
      SANJAKE_FSR_PATH="$(sanjake_to_wine_path "$REPO_ROOT/bin/fsr")"
      export SANJAKE_FSR_PATH
    fi
    if [[ "${SANJAKE_RADV_TRANSFER_QUEUE:-0}" == "1" ]]; then
      case ",${RADV_EXPERIMENTAL:-}," in
        *,transfer_queue,*) ;;
        ,,) export RADV_EXPERIMENTAL="transfer_queue" ;;
        *) export RADV_EXPERIMENTAL="${RADV_EXPERIMENTAL},transfer_queue" ;;
      esac
    fi
    if [[ -n "${SANJAKE_FSR_PATH:-}" ]]; then
      export SANJAKE_UPSCALER="${SANJAKE_UPSCALER:-fsr}"
      export SANJAKE_UPSCALER_SCALE="${SANJAKE_UPSCALER_SCALE:-balanced}"
    fi
    ;;
esac

PV_RW="$(sanjake_collect_pv_paths \
  "$REPO_ROOT" \
  "$GAME_DIR" \
  "$SANJAKE_LINUX_DATA" \
  "$SANJAKE_LINUX_CACHE" \
  "$WINEPREFIX" \
  "$SANJAKE_LINUX_DLSS_DIR" \
  "${dlss_symlinks[@]}")"
if [[ -n "$PV_RW" ]]; then
  export PRESSURE_VESSEL_FILESYSTEMS_RW="$PV_RW"
fi

SANJAKE_EXE_WIN="$(sanjake_to_wine_path "$SANJAKE_EXE")"
GAME_EXE_WIN="$(sanjake_to_wine_path "$GAME_EXE")"
LOG_WIN="$(sanjake_to_wine_path "$SANJAKE_LINUX_LOG")"

RUN_ARGS=("run" "$GAME_EXE_WIN")
if [[ "$DRY_RUN" -eq 0 ]]; then
  RUN_ARGS+=("--execute")
fi
RUN_ARGS+=("${PASS_ARGS[@]}")

if [[ "$PRINT_ENV" -eq 1 ]]; then
  cat <<EOF
GPU vendor:                   $GPU_VENDOR
PROTONPATH:                   $PROTONPATH
WINEPREFIX:                   $WINEPREFIX
SANJAKE_LINUX_DATA:              $SANJAKE_LINUX_DATA
SANJAKE_LINUX_CACHE:             $SANJAKE_LINUX_CACHE
PRESSURE_VESSEL_FILESYSTEMS_RW=${PRESSURE_VESSEL_FILESYSTEMS_RW:-}
SANJAKE_CACHE_DIR:               $SANJAKE_CACHE_DIR
SANJAKE_DATA_DIR:                $SANJAKE_DATA_DIR
SANJAKE_SHADER_REPLACE:          ${SANJAKE_SHADER_REPLACE:-}
SANJAKE_DLSS_PATH:               ${SANJAKE_DLSS_PATH:-}
SANJAKE_UPSCALER:                ${SANJAKE_UPSCALER:-}
SANJAKE_UPSCALER_SCALE:          ${SANJAKE_UPSCALER_SCALE:-}
SANJAKE_FRAME_GENERATION:        ${SANJAKE_FRAME_GENERATION:-}
SANJAKE_FRAME_GENERATOR:         ${SANJAKE_FRAME_GENERATOR:-}
SANJAKE_REFLEX:                  ${SANJAKE_REFLEX:-}
SANJAKE_DISPLAY_MODE:            ${SANJAKE_DISPLAY_MODE:-}
SANJAKE_PRELOAD_THREADS:         ${SANJAKE_PRELOAD_THREADS:-}
SANJAKE_DSTORAGE_WORKERS:        ${SANJAKE_DSTORAGE_WORKERS:-}
SANJAKE_EXE_WIN:                 $SANJAKE_EXE_WIN
GAME_EXE_WIN:                 $GAME_EXE_WIN
LOG_WIN:                      $LOG_WIN
EOF
  exit 0
fi

mkdir -p "$(dirname "$SANJAKE_LINUX_LOG")" "$SANJAKE_LINUX_DATA/data" "$SANJAKE_LINUX_CACHE/gl-shader-cache"
: > "$SANJAKE_LINUX_LOG"

BATCH_ARGS=()
for arg in "${RUN_ARGS[@]}"; do
  # Quote any argument that contains spaces for cmd.exe.
  if [[ "$arg" == *[[:space:]]* ]]; then
    BATCH_ARGS+=("\"$arg\"")
  else
    BATCH_ARGS+=("$arg")
  fi
done

BATCH_FILE="$(mktemp -p "$SANJAKE_LINUX_CACHE" sanjake-launch.XXXXXX.cmd)"
BATCH_WIN="$(sanjake_to_wine_path "$BATCH_FILE")"

cat > "$BATCH_FILE" <<EOF
@echo off
"$SANJAKE_EXE_WIN" ${BATCH_ARGS[*]} > "$LOG_WIN" 2>&1
set SANJAKE_RC=%ERRORLEVEL%
echo [sanjake exited with code %SANJAKE_RC%] >> "$LOG_WIN"
exit /b %SANJAKE_RC%
EOF

TAIL_PID=""
cleanup() {
  sanjake_inhibit_idle_stop
  if [[ -n "$TAIL_PID" ]]; then
    kill "$TAIL_PID" 2>/dev/null || true
    wait "$TAIL_PID" 2>/dev/null || true
  fi
  rm -f "$BATCH_FILE"
}
trap cleanup EXIT

if [[ "$NO_TAIL" -eq 0 ]]; then
  tail -n +1 -f "$SANJAKE_LINUX_LOG" &
  TAIL_PID=$!
fi

if [[ "$DRY_RUN" -eq 0 ]]; then
  sanjake_inhibit_idle_start || true
fi

# AMD's FidelityFX frame generation reads the Windows build and does not start on a Windows 10
# build, which is what a Proton prefix reports ("the context could not be made (FidelityFX 6)").
# Report Windows 11 to sanjake.exe only (Wine's per-program setting), once per prefix.
# SANJAKE_WIN11=0 leaves the prefix as it is.
if [[ "$DRY_RUN" -eq 0 && "$GPU_VENDOR" == "amd" && -n "${SANJAKE_FSR_PATH:-}" && "${SANJAKE_WIN11:-1}" != "0" ]]     && ! sanjake_has_win11_appdefault "$WINEPREFIX/pfx/user.reg"; then
  printf 'Reporting Windows 11 to sanjake.exe for FSR frame generation (SANJAKE_WIN11=0 skips this)...
'
  if ! umu-run reg add 'HKCU\Software\Wine\AppDefaults\sanjake.exe' /v Version /t REG_SZ /d win11 /f >/dev/null 2>&1; then
    printf 'warning: could not set Windows 11 for sanjake.exe: FSR frame generation may not start.
' >&2
  fi
fi

set +e
umu-run cmd /c "$BATCH_WIN"
UMU_RC=$?
set -e

sleep 0.2
SANJAKE_RC="$(sed -n 's/^\[sanjake exited with code \([0-9-]*\)\].*/\1/p' "$SANJAKE_LINUX_LOG" | tail -n 1 | tr -d '\r')"

# A run that ended before its first frame (#4000): say what is known and which
# Proton to try, whatever the exit status was.
sanjake_no_first_frame_hint "$SANJAKE_LINUX_LOG" "$PROTON_DIR"

if [[ "$UMU_RC" -ne 0 ]]; then
  exit "$UMU_RC"
fi
if [[ -n "$SANJAKE_RC" && "$SANJAKE_RC" -ne 0 ]]; then
  exit "$SANJAKE_RC"
fi
