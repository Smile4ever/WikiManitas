# Compiles a module of AutoWikiBrowser and runs it on one page. Everything comes in and goes out in base64, one value per line.
$ErrorActionPreference = 'Stop'
$utf = New-Object Text.UTF8Encoding $false
try { [Console]::OutputEncoding = $utf } catch {}
function Read-Part { $utf.GetString([Convert]::FromBase64String([Console]::In.ReadLine())) }
function Stop-With($why) { [Console]::Error.WriteLine($why); exit 1 }
$code = Read-Part; $title = Read-Part; $space = [int](Read-Part); $text = Read-Part
# Our own version of the functions of AutoWikiBrowser that modules use most, in C#.
$helper = Read-Part
# The wiki, for AutoWikiBrowser's own functions: the language, and then a line with number=name for every namespace.
$wiki = @((Read-Part) -split "`n" | Where-Object { $_ })
$vb = $code -match '(?im)^\s*Public\s+Function\s+ProcessArticle'
$refs = @([regex]::Matches($code, "(?m)^\s*(?://|')\s*reference:\s*(\S[^\r\n]*?)\s*$") | ForEach-Object { $_.Groups[1].Value })
$names = 'System', 'System.Collections.Generic', 'System.Linq', 'System.Text', 'System.Text.RegularExpressions'
if ($refs -match 'WikiFunctions\.dll$') { $names += 'WikiFunctions'; $helper = '' } elseif ($vb) { $helper = '' } else { $names += 'WikiFunctions', 'WikiFunctions.Parse' }
# On one line, so that the line numbers in an error are those of the module.
if ($vb) { $source = (($names | ForEach-Object { "Imports $_" }) -join "`n") + "`nPublic Class CustomModule`n" + $code + "`nEnd Class"; $before = $names.Count + 1 }
else { $source = (($names | ForEach-Object { "using $_;" }) -join ' ') + ' public class CustomModule { ' + $code + "`n}`n" + $helper; $before = 0 }
$more = @{}
if ($PSVersionTable.PSVersion.Major -lt 6) { $more.ReferencedAssemblies = @('System.Core') + $refs } elseif ($refs) { $more.ReferencedAssemblies = $refs }
$wrong = @()
try {
    foreach ($r in $refs) { if (Test-Path -LiteralPath $r) { [void][Reflection.Assembly]::LoadFrom($r) } }
    Add-Type -TypeDefinition $source -Language $(if ($vb) { 'VisualBasic' } else { 'CSharp' }) -IgnoreWarnings -ErrorVariable wrong -ErrorAction SilentlyContinue @more
} catch { if (-not $wrong) { $wrong = @($_) } }
if (-not ('CustomModule' -as [type])) {
    $first = "$($wrong | Where-Object { "$_" -match '\(\d+\)\s*:' } | Select-Object -First 1)"
    if ($first -match '\((\d+)\)\s*:\s*([^\r\n]*)') { Stop-With "line $([int]$Matches[1] - $before): $($Matches[2])" }
    Stop-With "$($wrong | Select-Object -First 1)"
}
# AutoWikiBrowser asks the wiki for its namespaces when it starts. Nobody did that here, so without this it only knows the English names.
$own = [AppDomain]::CurrentDomain.GetAssemblies() | Where-Object { $_.GetName().Name -eq 'WikiFunctions' } | Select-Object -First 1
if ($own -and $wiki.Count -gt 1) {
    try {
        $v = $own.GetType('WikiFunctions.Variables'); $any = [Reflection.BindingFlags]'Static,Public,NonPublic'
        if ($wiki[0] -ne '-') {
            $kind = $own.GetType('WikiFunctions.ProjectEnum')
            # This sets the language, and then stops at the namespaces that are not there yet.
            try { [void]$v.GetMethod('SetProject', [type[]]@([string], $kind)).Invoke($null, @([string]$wiki[0], [Enum]::Parse($kind, 'wikipedia'))) } catch {}
        }
        $now = $v.GetField('Namespaces', $any).GetValue($null); $english = $v.GetField('CanonicalNamespaces', $any).GetValue($null)
        foreach ($k in @($english.Keys)) { $now[$k] = $english[$k] }
        foreach ($l in $wiki[1..($wiki.Count - 1)]) { $n, $name = $l -split '=', 2; $now[[int]$n] = "${name}:" }
        $v.GetField('NamespaceAliases', $any).SetValue($null, $v.GetField('CanonicalNamespaceAliases', $any).GetValue($null))
        [void]$v.GetMethod('RegenerateRegexes', $any).Invoke($null, @())
    } catch {}
}
$summary = ''; $skip = $false
try { $new = (New-Object CustomModule).ProcessArticle($text, $title, $space, [ref]$summary, [ref]$skip) }
catch { $e = $_.Exception; while ($e.InnerException) { $e = $e.InnerException }; Stop-With $e.Message }
foreach ($x in "$new", "$summary", "$skip") { [Console]::Out.WriteLine([Convert]::ToBase64String($utf.GetBytes($x))) }
