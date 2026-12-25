# Create .gitignore for Windrop project
$gitignoreContent = @'
# Generated binaries and build outputs
/bin/
/obj/
/*.user
*.suo
*.userossettings

# Build artifacts (C#)
/Windrop.Core/bin/
/Windrop.Core/obj/
/Windrop.Contracts/bin/
/Windrop.Contracts/obj/
/app/client/bin/
/app/client/obj/

# Build artifacts (Rust)
/rust/target/
/rust/Cargo.lock

# Installer outputs
/build/
/build/stage/
/build/ci-client/
/build/ci-apple/
/docs/plugins/folder-drop

# Installer files
/*.setup.exe
/*.msi

# User-specific files
*.user
*.suo
*.userossettings

# PowerShell log
ps_*.log

# IDE specific
.vscode/
/.vs

# OS specific
.DS_Store
Thumbs.db

# Logs
*.log

# Environment variables
.env

# Cache
/.cache/

# Snapshots
build/snapshots/**

# Signed installers
build/signed/

# Upload artifacts
build/out/

# Stage directories
build/ci-client/
build/ci-apple/

# RDOC
.rdoc

# COC
.code-of-conduct.md

# Transformed project specific
Windrop-*.setup.exe

# App output
app/client/bin/
app/client/obj/

# Rust output
rust/target/
rust/Cargo.lock

# .NET
*.lib
*.exp
*.dll
*.tmp
'@

$gitignoreContent | Out-File -FilePath 'F:\windrop\windrop\.gitignore' -Encoding UTF8
Write-Host '.gitignore created successfully' -ForegroundColor Green