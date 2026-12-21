# Only the native relay runs. Both the browser and Skydive server are simulated.
$ErrorActionPreference='Stop'
$exe=(Resolve-Path 'target/release/windows-skydive-gui.exe').Path
function Send-BrowserFrame($stream, $message) {
    $data=[Text.Encoding]::UTF8.GetBytes($message)
    $stream.Write([BitConverter]::GetBytes($data.Length),0,4)
    $stream.Write($data,0,$data.Length)
    $stream.Flush()
}
function Read-BrowserFrame($stream) {
    $size=[byte[]]::new(4)
    if (!$stream.ReadExactlyAsync($size,0,4).AsTask().Wait(6000)) {throw 'Timeout waiting for header'}
    $buf=[byte[]]::new([BitConverter]::ToInt32($size,0))
    if (!$stream.ReadExactlyAsync($buf,0,$buf.Length).AsTask().Wait(3000)) {throw 'Timeout waiting for payload'}
    [Text.Encoding]::UTF8.GetString($buf)
}
foreach($legacy in $false,$true) {
    $name='skydive-'+[guid]::NewGuid().ToString('N')
    $dir=New-Item -ItemType Directory -Path "target\$name\GUI-Owl-MCP" -Force
    $server=[IO.Pipes.NamedPipeServerStream]::new($name,[IO.Pipes.PipeDirection]::InOut,1,[IO.Pipes.PipeTransmissionMode]::Byte,[IO.Pipes.PipeOptions]::Asynchronous)
    $info=[Diagnostics.ProcessStartInfo]::new($exe,'chrome-extension://dkgpkfclcdcjdpodmhkdmkdjfkjomkmd/')
    $info.Environment['LOCALAPPDATA']=$dir.Parent.FullName
    $info.UseShellExecute=$false
    $info.RedirectStandardInput=$true
    $info.RedirectStandardOutput=$true
    $info.CreateNoWindow=$true
    $proc=[Diagnostics.Process]::Start($info)
    try {
        $fromBrowser=$proc.StandardInput.BaseStream
        $toBrowser=$proc.StandardOutput.BaseStream
        if (!$legacy) {
            Send-BrowserFrame $fromBrowser '{"hello":2}'
            if ((Read-BrowserFrame $toBrowser) -ne '{"status":"offline"}') {throw 'Expected offline'}
        }
        Set-Content -LiteralPath "$dir\browser.pipe" -Value "\\.\pipe\$name" -NoNewline
        if (!$server.WaitForConnectionAsync().Wait(5000)) {throw 'No connection'}
        if (!$legacy -and (Read-BrowserFrame $toBrowser) -ne '{"status":"connected"}') {throw 'Expected connected'}
        Send-BrowserFrame $server '{"selector":"main"}'
        if ((Read-BrowserFrame $toBrowser) -ne '{"selector":"main"}') {throw 'Query mismatch'}
        Send-BrowserFrame $fromBrowser '{"text":"sample"}'
        if ((Read-BrowserFrame $server) -ne '{"text":"sample"}') {throw 'Reply mismatch'}
        "Native host round trip passed (legacy: $legacy)"
    } finally {
        $server.Dispose()
        $proc.StandardInput.Close()
        if (!$proc.WaitForExit(4000)) {throw 'Helper did not exit'}
    }
}
