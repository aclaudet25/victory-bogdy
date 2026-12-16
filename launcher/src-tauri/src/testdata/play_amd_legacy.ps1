# Synthetic parser fixture for releases before beta.23. Read as plain text in tests only.
param(
    [ValidateSet('series-x','series-s')][string]$Console='series-x',
    [ValidateSet('default','1080p-to-1440p','native-1440p','1080p-fsr')][string]$Picture='default',
    [switch]$FsrFrameGeneration, [switch]$FrameGenerationStartOff, [switch]$FsrFallback,
    [ValidateSet('none','cap-20','fewer-threads','rt-lite','b16-normal','b17-light')][string]$Experiment='none',
    [string]$RuntimeSwitches
)
$defaults = [ordered]@{ VICTORY_LOOP_GUARD = '0'; VICTORY_BVH_SKIP = '1' }
function Get-ExperimentSwitches {
    switch ($Experiment) {
        'cap-20' { return [ordered]@{ VICTORY_FPS_CAP = '20' } }
        'fewer-threads' { return [ordered]@{ VICTORY_THREADS = '4' } }
        'rt-lite' { return [ordered]@{ VICTORY_RT_NATIVE = '1'; VICTORY_BVH_HELD_MB = '1536' } }
        'b16-normal' { return [ordered]@{ VICTORY_LOOP_GUARD = '1' } }
        'b17-light' { return [ordered]@{ VICTORY_TEST_LIST = '1,2' } }
    }
}

$menuAllowed = [ordered]@{
    VICTORY_MENU_PICTURE = @('series-s-fsr','series-s','1080p-to-1440p','native-1440p','series-x','1080p-fsr')
    VICTORY_MENU_FSR_QUALITY = @('quality','balanced','performance')
    VICTORY_FSR_VERSION = @('','3.1','4')
    VICTORY_MENU_FRAMEGEN = @('0','2')
    VICTORY_FPS_LINE = @('0','1')
    VICTORY_PANEL = @('0','1')
    VICTORY_AMBIENT_FLOOR = @('0','low','medium','high')
    VICTORY_FULLSCREEN = @('','1')
    VICTORY_MOUSE_CAPTURE = @('','0','1')
    VICTORY_FPS_CAP = @('','20','24','30','40','50','60','90','120','144')
    VICTORY_IME_ENGLISH = @('','1')
    VICTORY_DISCORD_PRESENCE = @('','0')
    VICTORY_ANISOTROPY = @('','16','title')
    VICTORY_MOUSE_SENSITIVITY = @('0.5','1','1.5','2','3')
    VICTORY_MOUSE_INVERT_Y = @('0','1')
    VICTORY_KEY_A = @('','32','69','70')
    VICTORY_KEY_B = @('','27','71','81')
    VICTORY_KEY_X = @('','82','69','70')
    VICTORY_KEY_Y = @('','84','81','71')
    VICTORY_PAD_A = @('','B','X','Y')
    VICTORY_PAD_B = @('','A','X','Y')
    VICTORY_PAD_X = @('','A','B','Y')
    VICTORY_PAD_Y = @('','A','B','X')
}
