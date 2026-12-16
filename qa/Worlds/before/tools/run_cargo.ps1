param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)

$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\UNFOUND-Expansion\target"
$env:UNFOUND_HOME = "$env:LOCALAPPDATA\UNFOUND-Expansion\profile"
& cargo @CargoArgs
exit $LASTEXITCODE
