# Lines of V2.2 PLAY_AMD.ps1 (V2.2 test package, 2026-12-12) that hand memory choices to the engine.
$v22Keep = @{}; foreach ($n in 'BOGDY_KEPT_MIPS_MB','BOGDY_TEX_KEEP_RECENT','BOGDY_TEX_KEEP_FLOOR_MB','BOGDY_PSO_RETRY_ORIGINAL','BOGDY_NO_SPEED_DROP','BOGDY_DSTORAGE_PRIORITY','BOGDY_DSTORAGE_STATS','BOGDY_STREAM_STATS','BOGDY_KEEP_QUAD','BOGDY_QUAD_HOLD','BOGDY_MIP_PRECREATE','BOGDY_MEM_LOG','BOGDY_D3D12_DRED','BOGDY_TITLE_COUNTERS') { $v = [Environment]::GetEnvironmentVariable($n); if ($v) { $v22Keep[$n] = $v } }
foreach ($k in $v22Keep.Keys) { Set-Item "env:$k" $v22Keep[$k] }
        # layer goes by (--card-budget), both in MB, as VICTORY_STREAM_BUDGET_MB / VICTORY_CARD_BUDGET_MB.
        elseif ($k -eq 'STREAM_BUDGET_MB' -and $v -match '^\d{1,5}$') { $env:VICTORY_STREAM_BUDGET_MB = $v }
        elseif ($k -eq 'CARD_BUDGET_MB' -and $v -match '^\d{1,6}$') { $env:VICTORY_CARD_BUDGET_MB = $v }
if ($streamBudget) { $arguments += @('--stream-budget', "$streamBudget") }
if ($cardBudget) { $arguments += @('--card-budget', "$cardBudget") }
