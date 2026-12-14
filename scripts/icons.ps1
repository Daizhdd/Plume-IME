. "$PSScriptRoot\env.ps1"
cargo run --release --locked -p suyan --example icons
if ($LASTEXITCODE) { throw 'Could not generate the Suyan icons' }
