# Installe Baskul, le lance, le désinstalle et le réinstalle : la désinstallation ne laisse que les
# réglages, la réinstallation les retrouve avec le lancement au démarrage. À lancer sur une machine
# jetable (CI) : le Baskul de l'utilisateur serait remplacé.
param([Parameter(Mandatory)][string]$Setup, [Parameter(Mandatory)][string]$Exe)
$ErrorActionPreference = "Stop"

$folder = "$env:LOCALAPPDATA\Programs\Baskul"
$installed = "$folder\baskul.exe"
$uninstaller = "$folder\uninstall.exe"
$cache = "$env:LOCALAPPDATA\Baskul"
$settings = "$env:APPDATA\Baskul\config.toml"
$shortcut = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Baskul.lnk"
$appKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Baskul"
$runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$notificationKey = "HKCU:\Software\Classes\AppUserModelId\net.starbreakers.baskul"
$options = "`"--config`" `"$settings`""

function Check($what, $isRight) {
  if (-not $isRight) { throw "Échec : $what" }
  Write-Output "OK : $what"
}

function Run($file, $arguments) {
  $process = Start-Process $file -ArgumentList $arguments -Wait -PassThru
  Check "$(Split-Path $file -Leaf) $arguments" ($process.ExitCode -eq 0)
}

function WaitFor($what, $test) {
  $deadline = (Get-Date).AddSeconds(60)
  while (-not (& $test) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 500 }
  Check $what (& $test)
}

function StartCommand { (Get-ItemProperty $runKey).Baskul }
function InstalledVersion { (Get-ItemProperty $appKey).DisplayVersion }
function IsRunning { [bool](Get-Process baskul -ErrorAction SilentlyContinue) }
function IsAnswering { (Start-Process $installed -ArgumentList "status" -Wait -PassThru).ExitCode -eq 0 }

Run $Setup "/S"
Check "le programme installé est celui du zip" ((Get-FileHash $installed).Hash -eq (Get-FileHash $Exe).Hash)
Check "signature intacte" ((Get-AuthenticodeSignature $installed).Status -ne "HashMismatch")
Check "raccourci dans le menu Démarrer" (Test-Path $shortcut)
$version = InstalledVersion
Check "Windows connaît l'app" $version

# Comme après une mise à jour intégrée, qui ne passe pas par l'installateur
Set-ItemProperty $appKey DisplayVersion "0.0.1"
Start-Process $installed
WaitFor "Baskul répond" { IsAnswering }
Check "réglages créés" (Test-Path $settings)
WaitFor "version corrigée dans la liste des applications" { (InstalledVersion) -eq $version }

# Absente de certaines sessions Windows neuves
if (-not (Test-Path $runKey)) { New-Item $runKey | Out-Null }

# Un Baskul sorti du zip, lancé au démarrage de Windows, laisse la place à celui de l'installateur
Set-ItemProperty $runKey Baskul "`"C:\Ancien dossier\baskul.exe`" $options"
Run $Setup "/S"
Check "Baskul fermé avant l'installation" (-not (IsRunning))
Check "lancement au démarrage repris, options comprises" ((StartCommand) -eq "`"$installed`" $options")

Start-Process $installed
WaitFor "Baskul répond après la réinstallation" { IsAnswering }
$settingsHash = (Get-FileHash $settings).Hash
New-Item $notificationKey -Force | Out-Null
New-Item -ItemType Directory "$cache\clipboard" -Force | Out-Null

# L'installateur d'une autre version désinstalle d'abord l'ancienne, avec cette variable
$env:BASKUL_REINSTALL = "1"
Run $uninstaller "/S"
Remove-Item Env:BASKUL_REINSTALL
Check "Baskul fermé avant la désinstallation" (-not (IsRunning))
Check "remplacement : programme retiré" (-not (Test-Path $folder))
Check "remplacement : raccourci et lancement au démarrage gardés" ((Test-Path $shortcut) -and (StartCommand))

Run $Setup "/S"
Run $uninstaller "/S"
Check "programme retiré" (-not (Test-Path $folder) -and -not (Test-Path $appKey))
Check "raccourcis retirés" (-not (Test-Path $shortcut) -and -not (Test-Path "$([Environment]::GetFolderPath('Desktop'))\Baskul.lnk"))
Check "lancement au démarrage retiré" (-not (StartCommand))
Check "source des notifications retirée" (-not (Test-Path $notificationKey))
Check "fichiers temporaires retirés" (-not (Test-Path $cache))
Check "réglages gardés" ((Get-FileHash $settings).Hash -eq $settingsHash)

Run $Setup "/S"
Check "lancement au démarrage retrouvé, options comprises" ((StartCommand) -eq "`"$installed`" $options")
Run $uninstaller "/S /DELETEAPPDATA"
Check "réglages retirés sur demande" (-not (Test-Path (Split-Path $settings)))
Run $Setup "/S"
Check "rien ne revient après une désinstallation complète" (-not (StartCommand))
Run $uninstaller "/S"
