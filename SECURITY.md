# Security Policy

## Architecture & Trust Boundary

ByteOn-RS is a Rust port of ByteOn and keeps the same user-mode-only trust boundary:

- **No kernel drivers:** ByteOn-RS does not install, unpack or load any `.sys` driver.
- **No elevated service:** monitoring and process management run at standard user privileges.
- **No network access at runtime:** telemetry is read locally from Windows APIs and PDH counters. ByteOn-RS does not phone home and has no updater.
- **Process control uses OS permissions:** ending, pausing or re-prioritizing a process goes through standard Win32 APIs (`OpenProcess`, `TerminateProcess`, `SetPriorityClass`, `NtSuspendProcess`/`NtResumeProcess`). ByteOn-RS refuses PID 0, PID 4 and its own PID. Ending a process always requires confirmation in the UI.
- **Optional `nvml.dll`:** loaded only if present in the default driver search paths to read NVIDIA sensors; it is not bundled.
- **Data stays local:** settings and network totals are written to `%APPDATA%\ByteOn-RS` or a local `data` folder in portable mode.

## Supported Versions

| Version | Supported | Notes |
| --- | --- | --- |
| `0.1.x` (Windows 10/11 x64) | Yes | Initial Rust port |

## Reporting a Vulnerability

Please do not open a public GitHub issue for security vulnerabilities. Report them privately through **GitHub Security Advisories** (**Security -> Advisories -> Report a vulnerability**) on this repository.

Include the affected component, the ByteOn-RS version, your Windows build, reproduction steps and any proof of concept. Reports will be acknowledged and investigated before coordinated disclosure.
