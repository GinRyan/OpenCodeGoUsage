# Set user-level RUSTUP_HOME / CARGO_HOME to D:/Env/Rustc (registry HKCU\Environment)
$ErrorActionPreference = "Stop"
[Environment]::SetEnvironmentVariable("RUSTUP_HOME", "D:/Env/Rustc", "User")
[Environment]::SetEnvironmentVariable("CARGO_HOME", "D:/Env/Rustc", "User")
Write-Host "=== written to User environment (HKCU\Environment) ==="
Write-Host ("RUSTUP_HOME = " + [Environment]::GetEnvironmentVariable("RUSTUP_HOME", "User"))
Write-Host ("CARGO_HOME  = " + [Environment]::GetEnvironmentVariable("CARGO_HOME", "User"))
Write-Host ""
Write-Host "NOTE: existing terminal windows do NOT refresh. Open a NEW terminal to apply."
