<#
.SYNOPSIS
poc のテストを、ほかの作業を妨げない優先度と並列数で実行する。

.DESCRIPTION
実行中だけこのシェルの優先度を BelowNormal に下げる。cargo と rustc は優先度を引き継ぐ。
出力は画面に出しつつ test.log にも書く。終了コードは cargo のものを返す。

.PARAMETER Jobs
同時に走らせるコンパイルの数。

.PARAMETER Test
実行するテストファイルの名前（tests/ 配下、拡張子なし）。省くとすべて実行する。

.EXAMPLE
./test.ps1
./test.ps1 -Test compiler -Jobs 4
#>
param(
    [int]$Jobs = 6,
    [string]$Test
)

$target = if ($Test) { @('--test', $Test) } else { @() }
$shell = Get-Process -Id $PID
$original = $shell.PriorityClass

Push-Location $PSScriptRoot
try {
    if ($IsWindows) { $shell.PriorityClass = 'BelowNormal' }
    cargo test -j $Jobs @target -- --test-threads=2 2>&1 | Tee-Object -FilePath test.log
    exit $LASTEXITCODE
}
finally {
    if ($IsWindows) { $shell.PriorityClass = $original }
    Pop-Location
}
