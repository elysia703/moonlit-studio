# Dot-source after Starship initialization. No subprocess or file I/O per prompt.
if (Test-Path Function:Invoke-Starship-PreCommand) {
    Write-Warning 'Existing Starship pre-command hook detected; leaving it unchanged.'
    return
}
$global:MoonlitConfigDir = (Split-Path $PSScriptRoot -Parent).Replace('\', '/')
function global:Invoke-Starship-PreCommand {
    param([int] $Width = $Host.UI.RawUI.WindowSize.Width)
    $dir = $global:MoonlitConfigDir
    if ($env:STARSHIP_CONFIG -and $env:STARSHIP_CONFIG.Replace('\', '/') -notin @(
        "$dir/starship.toml", "$dir/moonlit/medium.toml", "$dir/moonlit/compact.toml"
    )) { return }
    $env:STARSHIP_CONFIG = if ($width -le 0 -or $width -ge 90) {
        "$dir/starship.toml"
    } elseif ($width -ge 64) {
        "$dir/moonlit/medium.toml"
    } else {
        "$dir/moonlit/compact.toml"
    }
}
