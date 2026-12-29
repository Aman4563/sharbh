//! Zero-dependency pure-Rust templates for POSIX `install.sh` and Windows `install.ps1`.
//! Shared between `tools/srx-xtask` and `tools/srx-site` via `#[path]`.

pub fn render_install_sh(allowed_signers: &str) -> String {
    let signers = allowed_signers.trim_end();
    format!(
        r#"#!/bin/sh
set -eu

TOOL="sharbh"
TAG=""
INSTALL_DIR="${{TANTRH_INSTALL_DIR:-$HOME/.local/bin}}"
REQUIRE_SIG=0
VERIFY_SIG=1

usage() {{
  cat <<'EOF'
Usage: install.sh [--tool <name|all>] [--tag <v...>] [--dir <path>] [--require-sig] [--no-sig-verify]

Tools:
  sharbh     Sharbh ADE CLI and TUI (default)
  shulni     Shulni compiler, LSP, and C11 bridge
  prangri    Prangri GUI toolkit, SBC renderer, and C11 headers
  mandrh     Mandrh agentic OS lifecycle CLI
  gateway    Sharbh Gateway blind-streaming inference router
  hub        Sharbh Hub TUF/DSSE catalog tool
  cagebench  CageBench ADE confinement benchmark
  all        Install all seven Tantrh tools

Options:
  --tag <v...>     Install an explicit release tag (default: latest non-draft release)
  --dir <path>     Install binaries into <path> (default: ~/.local/bin)
  --require-sig    Fail if ssh-keygen is missing for SSHSIG verification
  --no-sig-verify  Skip OpenSSH SSHSIG verification (SHA-256 is always verified)
  -h, --help       Show this help text
EOF
}}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --tool)
      [ "$#" -ge 2 ] || {{ echo "ERROR: Missing value for --tool" >&2; exit 1; }}
      TOOL="$2"
      shift 2
      ;;
    --tag)
      [ "$#" -ge 2 ] || {{ echo "ERROR: Missing value for --tag" >&2; exit 1; }}
      TAG="$2"
      shift 2
      ;;
    --dir)
      [ "$#" -ge 2 ] || {{ echo "ERROR: Missing value for --dir" >&2; exit 1; }}
      INSTALL_DIR="$2"
      shift 2
      ;;
    --require-sig)
      REQUIRE_SIG=1
      shift
      ;;
    --no-sig-verify)
      VERIFY_SIG=0
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: Unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

case "$TOOL" in
  sharbh|shulni|prangri|mandrh|gateway|hub|cagebench|all) ;;
  *)
    echo "ERROR: Unsupported tool '$TOOL'." >&2
    exit 1
    ;;
esac

if [ "$TOOL" = "all" ] && [ -n "$TAG" ]; then
  echo "ERROR: --tag cannot be combined with --tool all." >&2
  exit 1
fi

need_cmd() {{
  command -v "$1" >/dev/null 2>&1 || {{ echo "ERROR: Required command '$1' not found." >&2; exit 1; }}
}}

need_cmd curl
need_cmd tar
need_cmd uname

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$OS" in
  Darwin) OS_PART="apple-darwin" ;;
  Linux)  OS_PART="unknown-linux-gnu" ;;
  *)
    echo "ERROR: Unsupported OS '$OS'." >&2
    exit 1
    ;;
esac
case "$ARCH" in
  arm64|aarch64) ARCH_PART="aarch64" ;;
  x86_64|amd64)  ARCH_PART="x86_64" ;;
  *)
    echo "ERROR: Unsupported architecture '$ARCH'." >&2
    exit 1
    ;;
esac
TRIPLE="${{ARCH_PART}}-${{OS_PART}}"

sha256_of() {{
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{{print $1}}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{{print $1}}'
  else
    echo "ERROR: Neither sha256sum nor shasum found." >&2
    exit 1
  fi
}}

TMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TMP_ROOT"' EXIT

SIGNERS_FILE="$TMP_ROOT/allowed_signers"
cat <<'EOF' > "$SIGNERS_FILE"
{signers}
EOF

resolve_latest_tag() {{
  repo="$1"
  api_url="https://api.github.com/repos/${{repo}}/releases?per_page=10"
  json="$(curl -fsSL -H "Accept: application/vnd.github+json" "$api_url")"
  found="$(printf '%s\n' "$json" | tr ',' '\n' | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' | head -n 1 || true)"
  if [ -z "$found" ]; then
    echo "ERROR: Could not resolve latest release tag for ${{repo}}." >&2
    exit 1
  fi
  printf '%s' "$found"
}}

install_one() {{
  slug="$1"
  req_tag="$2"
  case "$slug" in
    sharbh)    repo="Tantrh/sharbh";    stem="sharbh-cli"; principal="sarvex@sharbh" ;;
    shulni)    repo="Tantrh/shulni";    stem="shulni";     principal="sarvex@shulni" ;;
    prangri)   repo="Tantrh/prangri";   stem="prangri";    principal="sarvex@prangri" ;;
    mandrh)    repo="Tantrh/mandrh";    stem="mandrh";     principal="sarvex@mandrh" ;;
    gateway)   repo="Tantrh/gateway";   stem="gateway";    principal="sarvex@gateway" ;;
    hub)       repo="Tantrh/hub";       stem="hub";        principal="sarvex@hub" ;;
    cagebench) repo="Tantrh/cagebench"; stem="cagebench";  principal="sarvex@cagebench" ;;
    *) echo "ERROR: Unknown tool '$slug'." >&2; exit 1 ;;
  esac

  if [ -n "$req_tag" ]; then
    tag="$req_tag"
  else
    tag="$(resolve_latest_tag "$repo")"
  fi

  case "$tag" in
    v*) ver="$(printf '%s' "$tag" | sed 's/^v//; s/-r[0-9][0-9]*$//')" ;;
    *)  echo "ERROR: Tag '$tag' must start with 'v'." >&2; exit 1 ;;
  esac

  archive="${{stem}}-v${{ver}}-${{TRIPLE}}.tar.gz"
  base_url="https://github.com/${{repo}}/releases/download/${{tag}}"
  work="$TMP_ROOT/$slug"
  extract="$work/extract"
  mkdir -p "$work" "$extract" "$INSTALL_DIR"

  echo "==> Downloading ${{repo}} ${{tag}} (${{archive}})"
  curl -fsSL "$base_url/SHA256SUMS" -o "$work/SHA256SUMS"
  curl -fsSL "$base_url/SHA256SUMS.sig" -o "$work/SHA256SUMS.sig"
  curl -fsSL "$base_url/$archive" -o "$work/$archive"

  if [ "$VERIFY_SIG" -eq 1 ]; then
    if command -v ssh-keygen >/dev/null 2>&1; then
      ssh-keygen -Y verify -f "$SIGNERS_FILE" -I "$principal" -n file -s "$work/SHA256SUMS.sig" < "$work/SHA256SUMS" >/dev/null
      echo "    Verified SSHSIG for ${{principal}}"
    elif [ "$REQUIRE_SIG" -eq 1 ]; then
      echo "ERROR: ssh-keygen not found and --require-sig was set." >&2
      exit 1
    else
      echo "    WARN: ssh-keygen not found; skipping SSHSIG verification (SHA-256 still enforced)." >&2
    fi
  fi

  expected="$(awk -v f="$archive" '$2 == f {{print tolower($1)}}' "$work/SHA256SUMS")"
  if [ -z "$expected" ]; then
    echo "ERROR: Archive '${{archive}}' not listed in SHA256SUMS." >&2
    exit 1
  fi
  actual="$(sha256_of "$work/$archive" | tr '[:upper:]' '[:lower:]')"
  if [ "$expected" != "$actual" ]; then
    echo "ERROR: SHA-256 mismatch for ${{archive}} (expected ${{expected}}, got ${{actual}})." >&2
    exit 1
  fi
  echo "    Verified SHA-256 (${{actual}})"

  tar -xzf "$work/$archive" -C "$extract"
  prefix="$(dirname "$INSTALL_DIR")"

  case "$slug" in
    sharbh)
      cp "$extract/bin/srx" "$INSTALL_DIR/srx"
      chmod 755 "$INSTALL_DIR/srx"
      if [ -d "$extract/libexec/sharbh" ]; then
        mkdir -p "$prefix/libexec/sharbh"
        cp -R "$extract/libexec/sharbh/." "$prefix/libexec/sharbh/"
        chmod 755 "$prefix/libexec/sharbh/"*
      fi
      ;;
    shulni)
      for b in srx-sn sn-lsp sn-bridge sn-reg; do
        cp "$extract/bin/$b" "$INSTALL_DIR/$b"
        chmod 755 "$INSTALL_DIR/$b"
      done
      if [ -d "$extract/share/shulni" ]; then
        mkdir -p "$prefix/share/shulni"
        cp -R "$extract/share/shulni/." "$prefix/share/shulni/"
      fi
      ;;
    prangri)
      for b in srx-sbc srx-gui; do
        cp "$extract/bin/$b" "$INSTALL_DIR/$b"
        chmod 755 "$INSTALL_DIR/$b"
      done
      if [ -d "$extract/include/prangri" ]; then
        mkdir -p "$prefix/include/prangri"
        cp -R "$extract/include/prangri/." "$prefix/include/prangri/"
      fi
      ;;
    mandrh)
      cp "$extract/bin/mn" "$INSTALL_DIR/mn"
      chmod 755 "$INSTALL_DIR/mn"
      ;;
    gateway)
      cp "$extract/bin/srx-gateway" "$INSTALL_DIR/srx-gateway"
      chmod 755 "$INSTALL_DIR/srx-gateway"
      ;;
    hub)
      cp "$extract/bin/srx-hub" "$INSTALL_DIR/srx-hub"
      chmod 755 "$INSTALL_DIR/srx-hub"
      ;;
    cagebench)
      cp "$extract/bin/cagebench" "$INSTALL_DIR/cagebench"
      chmod 755 "$INSTALL_DIR/cagebench"
      mkdir -p "$prefix/share/cagebench"
      for d in adapters tasks disputes paper; do
        if [ -d "$extract/$d" ]; then
          rm -rf "$prefix/share/cagebench/$d"
          cp -R "$extract/$d" "$prefix/share/cagebench/$d"
        fi
      done
      ;;
  esac

  echo "    Installed ${{slug}} (${{tag}}) into ${{INSTALL_DIR}}"
}}

if [ "$TOOL" = "all" ]; then
  for item in sharbh shulni prangri mandrh gateway hub cagebench; do
    install_one "$item" ""
  done
else
  install_one "$TOOL" "$TAG"
fi

case ":${{PATH:-}}:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "NOTE: Add $INSTALL_DIR to your PATH." ;;
esac
"#
    )
}

pub fn render_install_ps1(allowed_signers: &str) -> String {
    let signers = allowed_signers.trim_end();
    format!(
        r#"<#
.SYNOPSIS
  Install Tantrh tools on Windows (x64 and arm64) with SHA-256 and OpenSSH SSHSIG verification.
#>
[CmdletBinding()]
param(
  [ValidateSet('sharbh', 'shulni', 'prangri', 'mandrh', 'gateway', 'hub', 'cagebench', 'all')]
  [string]$Tool = 'sharbh',
  [string]$Tag = '',
  [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Tantrh\bin'),
  [switch]$AddToPath,
  [switch]$RequireSig,
  [switch]$NoSigVerify
)

$ErrorActionPreference = 'Stop'

if ($Tool -eq 'all' -and -not [string]::IsNullOrWhiteSpace($Tag)) {{
  throw '-Tag cannot be combined with -Tool all.'
}}

$archRaw = if ($env:PROCESSOR_ARCHITEW6432) {{ $env:PROCESSOR_ARCHITEW6432 }} else {{ $env:PROCESSOR_ARCHITECTURE }}
switch ($archRaw.ToUpperInvariant()) {{
  'ARM64' {{ $triple = 'aarch64-pc-windows-msvc' }}
  'AMD64' {{ $triple = 'x86_64-pc-windows-msvc' }}
  default {{ throw "Unsupported Windows architecture: $archRaw" }}
}}

$tmpRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("tantrh-install-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmpRoot -Force | Out-Null

$signersPath = Join-Path $tmpRoot 'allowed_signers'
@'
{signers}
'@ | Set-Content -LiteralPath $signersPath -Encoding Ascii

function Resolve-LatestTag([string]$repo) {{
  $uri = "https://api.github.com/repos/$repo/releases?per_page=10"
  $headers = @{{ 'Accept' = 'application/vnd.github+json'; 'User-Agent' = 'tantrh-installer' }}
  $releases = Invoke-RestMethod -Uri $uri -Headers $headers
  foreach ($rel in $releases) {{
    if (-not $rel.draft -and $rel.tag_name -match '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$') {{
      return [string]$rel.tag_name
    }}
  }}
  throw "Could not resolve latest release tag for $repo."
}}

function Expand-ZipArchive([string]$zipPath, [string]$destDir) {{
  New-Item -ItemType Directory -Path $destDir -Force | Out-Null
  $bsdtar = Join-Path $env:SystemRoot 'System32\tar.exe'
  if (Test-Path -LiteralPath $bsdtar) {{
    & $bsdtar -xf $zipPath -C $destDir
    if ($LASTEXITCODE -eq 0) {{ return }}
  }}
  Expand-Archive -LiteralPath $zipPath -DestinationPath $destDir -Force
}}

function Install-One([string]$slug, [string]$reqTag) {{
  $spec = switch ($slug) {{
    'sharbh'    {{ @{{ Repo = 'Tantrh/sharbh';    Stem = 'sharbh-cli'; Principal = 'sarvex@sharbh' }} }}
    'shulni'    {{ @{{ Repo = 'Tantrh/shulni';    Stem = 'shulni';     Principal = 'sarvex@shulni' }} }}
    'prangri'   {{ @{{ Repo = 'Tantrh/prangri';   Stem = 'prangri';    Principal = 'sarvex@prangri' }} }}
    'mandrh'    {{ @{{ Repo = 'Tantrh/mandrh';    Stem = 'mandrh';     Principal = 'sarvex@mandrh' }} }}
    'gateway'   {{ @{{ Repo = 'Tantrh/gateway';   Stem = 'gateway';    Principal = 'sarvex@gateway' }} }}
    'hub'       {{ @{{ Repo = 'Tantrh/hub';       Stem = 'hub';        Principal = 'sarvex@hub' }} }}
    'cagebench' {{ @{{ Repo = 'Tantrh/cagebench'; Stem = 'cagebench';  Principal = 'sarvex@cagebench' }} }}
  }}

  $resolvedTag = if ([string]::IsNullOrWhiteSpace($reqTag)) {{ Resolve-LatestTag $spec.Repo }} else {{ $reqTag }}
  if ($resolvedTag -notmatch '^v(.+?)(?:-r[0-9]+)?$') {{
    throw "Invalid release tag: $resolvedTag"
  }}
  $ver = $Matches[1]
  $archive = "$($spec.Stem)-v$ver-$triple.zip"
  $baseUrl = "https://github.com/$($spec.Repo)/releases/download/$resolvedTag"

  $work = Join-Path $tmpRoot $slug
  $extract = Join-Path $work 'extract'
  New-Item -ItemType Directory -Path $work -Force | Out-Null
  New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

  $sumsPath = Join-Path $work 'SHA256SUMS'
  $sigPath = Join-Path $work 'SHA256SUMS.sig'
  $zipPath = Join-Path $work $archive

  Write-Host "==> Downloading $($spec.Repo) $resolvedTag ($archive)"
  Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS" -OutFile $sumsPath -UseBasicParsing
  Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS.sig" -OutFile $sigPath -UseBasicParsing
  Invoke-WebRequest -Uri "$baseUrl/$archive" -OutFile $zipPath -UseBasicParsing

  if (-not $NoSigVerify) {{
    $sshKeygen = Get-Command ssh-keygen -ErrorAction SilentlyContinue
    if ($sshKeygen) {{
      $rawSums = Get-Content -LiteralPath $sumsPath -Raw
      $rawSums | & $sshKeygen.Source -Y verify -f $signersPath -I $spec.Principal -n file -s $sigPath | Out-Null
      if ($LASTEXITCODE -ne 0) {{
        throw "SSHSIG verification failed for $($spec.Principal)."
      }}
      Write-Host "    Verified SSHSIG for $($spec.Principal)"
    }} elseif ($RequireSig) {{
      throw 'ssh-keygen not found and -RequireSig was set.'
    }} else {{
      Write-Warning 'ssh-keygen not found; skipping SSHSIG verification (SHA-256 still enforced).'
    }}
  }}

  $expected = $null
  foreach ($line in Get-Content -LiteralPath $sumsPath) {{
    if ($line -match '^([0-9a-fA-F]{{64}})\s+\*?(.+)$' -and $Matches[2].Trim() -eq $archive) {{
      $expected = $Matches[1].ToLowerInvariant()
      break
    }}
  }}
  if (-not $expected) {{
    throw "Archive '$archive' not listed in SHA256SUMS."
  }}
  $actual = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($expected -ne $actual) {{
    throw "SHA-256 mismatch for $archive (expected $expected, got $actual)."
  }}
  Write-Host "    Verified SHA-256 ($actual)"

  Expand-ZipArchive -zipPath $zipPath -destDir $extract
  $prefix = Split-Path -Parent $InstallDir

  switch ($slug) {{
    'sharbh' {{
      Get-ChildItem -LiteralPath $extract -Filter '*.exe' -File | Copy-Item -Destination $InstallDir -Force
    }}
    'shulni' {{
      foreach ($exe in @('srx-sn.exe', 'sn-lsp.exe', 'sn-bridge.exe', 'sn-reg.exe')) {{
        Copy-Item -LiteralPath (Join-Path $extract $exe) -Destination (Join-Path $InstallDir $exe) -Force
      }}
    }}
    'prangri' {{
      foreach ($exe in @('srx-sbc.exe', 'srx-gui.exe')) {{
        Copy-Item -LiteralPath (Join-Path $extract $exe) -Destination (Join-Path $InstallDir $exe) -Force
      }}
    }}
    'mandrh' {{
      Copy-Item -LiteralPath (Join-Path $extract 'bin\mn.exe') -Destination (Join-Path $InstallDir 'mn.exe') -Force
    }}
    'gateway' {{
      Copy-Item -LiteralPath (Join-Path $extract 'bin\srx-gateway.exe') -Destination (Join-Path $InstallDir 'srx-gateway.exe') -Force
    }}
    'hub' {{
      Copy-Item -LiteralPath (Join-Path $extract 'bin\srx-hub.exe') -Destination (Join-Path $InstallDir 'srx-hub.exe') -Force
    }}
    'cagebench' {{
      Copy-Item -LiteralPath (Join-Path $extract 'bin\cagebench.exe') -Destination (Join-Path $InstallDir 'cagebench.exe') -Force
      $shareDir = Join-Path $prefix 'share\cagebench'
      New-Item -ItemType Directory -Path $shareDir -Force | Out-Null
      foreach ($d in @('adapters', 'tasks', 'disputes', 'paper')) {{
        $src = Join-Path $extract $d
        if (Test-Path -LiteralPath $src) {{
          Copy-Item -LiteralPath $src -Destination $shareDir -Recurse -Force
        }}
      }}
    }}
  }}

  Write-Host "    Installed $slug ($resolvedTag) into $InstallDir"
}}

try {{
  if ($Tool -eq 'all') {{
    foreach ($item in @('sharbh', 'shulni', 'prangri', 'mandrh', 'gateway', 'hub', 'cagebench')) {{
      Install-One $item ''
    }}
  }} else {{
    Install-One $Tool $Tag
  }}

  if ($AddToPath) {{
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $userPath -or ($userPath -split ';') -notcontains $InstallDir) {{
      $newPath = if ($userPath) {{ "$userPath;$InstallDir" }} else {{ $InstallDir }}
      [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
      Write-Host "    Added $InstallDir to user PATH."
    }}
  }}
}} finally {{
  if (Test-Path -LiteralPath $tmpRoot) {{
    Remove-Item -LiteralPath $tmpRoot -Recurse -Force -ErrorAction SilentlyContinue
  }}
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SIGNERS: &str = "sarvex@sharbh,sarvex@shulni,sarvex@prangri,sarvex@mandrh,sarvex@gateway,sarvex@hub,sarvex@cagebench namespaces=\"file\" ssh-ed25519 AAAATEST";

    #[test]
    fn install_sh_covers_all_seven_repos_and_principals() {
        let sh = render_install_sh(TEST_SIGNERS);
        assert!(sh.starts_with("#!/bin/sh\n"));
        for slug in [
            "sharbh",
            "shulni",
            "prangri",
            "mandrh",
            "gateway",
            "hub",
            "cagebench",
        ] {
            assert!(
                sh.contains(&format!("Tantrh/{slug}")),
                "missing repo {slug}"
            );
            assert!(
                sh.contains(&format!("sarvex@{slug}")),
                "missing principal {slug}"
            );
        }
        assert!(sh.contains("sharbh-cli"));
        assert!(sh.contains("ssh-keygen -Y verify"));
        assert!(sh.contains("SHA256SUMS.sig"));
        assert!(sh.contains(TEST_SIGNERS));
        assert!(!sh.contains("<SHA256_PENDING>"));
    }

    #[test]
    fn install_ps1_covers_all_seven_repos_and_zip_layouts() {
        let ps1 = render_install_ps1(TEST_SIGNERS);
        for slug in [
            "sharbh",
            "shulni",
            "prangri",
            "mandrh",
            "gateway",
            "hub",
            "cagebench",
        ] {
            assert!(
                ps1.contains(&format!("Tantrh/{slug}")),
                "missing repo {slug}"
            );
            assert!(
                ps1.contains(&format!("sarvex@{slug}")),
                "missing principal {slug}"
            );
        }
        assert!(ps1.contains("bin\\mn.exe"));
        assert!(ps1.contains("bin\\srx-gateway.exe"));
        assert!(ps1.contains("bin\\srx-hub.exe"));
        assert!(ps1.contains("bin\\cagebench.exe"));
        assert!(ps1.contains("Get-FileHash"));
        assert!(ps1.contains(TEST_SIGNERS));
        assert!(!ps1.contains("<SHA256_PENDING>"));
    }
}
