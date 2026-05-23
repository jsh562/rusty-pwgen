
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'rusty-pwgen' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'rusty-pwgen'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'rusty-pwgen' {
            [CompletionResult]::new('-N', '-N ', [CompletionResultType]::ParameterName, 'Override count (wins over positional count)')
            [CompletionResult]::new('--num-passwords', '--num-passwords', [CompletionResultType]::ParameterName, 'Override count (wins over positional count)')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Drop these characters from the active set (implies `-s`)')
            [CompletionResult]::new('--remove-chars', '--remove-chars', [CompletionResultType]::ParameterName, 'Drop these characters from the active set (implies `-s`)')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Reproducible mode: SHA256(file ++ "#" ++ suffix) → ChaCha20Rng seed. WARNING: deterministic; not for high-value secrets')
            [CompletionResult]::new('--sha1', '--sha1', [CompletionResultType]::ParameterName, 'Reproducible mode: SHA256(file ++ "#" ++ suffix) → ChaCha20Rng seed. WARNING: deterministic; not for high-value secrets')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Capitalize sprinkle layer on (default for pronounceable mode)')
            [CompletionResult]::new('--capitalize', '--capitalize', [CompletionResultType]::ParameterName, 'Capitalize sprinkle layer on (default for pronounceable mode)')
            [CompletionResult]::new('-A', '-A ', [CompletionResultType]::ParameterName, 'Capitalize sprinkle layer off')
            [CompletionResult]::new('--no-capitalize', '--no-capitalize', [CompletionResultType]::ParameterName, 'Capitalize sprinkle layer off')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Numeral sprinkle layer on (default for pronounceable mode)')
            [CompletionResult]::new('--numerals', '--numerals', [CompletionResultType]::ParameterName, 'Numeral sprinkle layer on (default for pronounceable mode)')
            [CompletionResult]::new('-0', '-0', [CompletionResultType]::ParameterName, 'Numeral sprinkle layer off')
            [CompletionResult]::new('--no-numerals', '--no-numerals', [CompletionResultType]::ParameterName, 'Numeral sprinkle layer off')
            [CompletionResult]::new('-y', '-y', [CompletionResultType]::ParameterName, 'Include symbols in the active character set')
            [CompletionResult]::new('--symbols', '--symbols', [CompletionResultType]::ParameterName, 'Include symbols in the active character set')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Secure (random) mode — no phoneme constraints')
            [CompletionResult]::new('--secure', '--secure', [CompletionResultType]::ParameterName, 'Secure (random) mode — no phoneme constraints')
            [CompletionResult]::new('-B', '-B ', [CompletionResultType]::ParameterName, 'Drop ambiguous characters (l 1 0 O I)')
            [CompletionResult]::new('--ambiguous', '--ambiguous', [CompletionResultType]::ParameterName, 'Drop ambiguous characters (l 1 0 O I)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'No vowels (implies `-s`)')
            [CompletionResult]::new('--no-vowels', '--no-vowels', [CompletionResultType]::ParameterName, 'No vowels (implies `-s`)')
            [CompletionResult]::new('-1', '-1', [CompletionResultType]::ParameterName, 'Force one password per line (no columnar output)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Force columnar output regardless of TTY status')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Enable strict upstream-pwgen compat mode')
            [CompletionResult]::new('--no-strict', '--no-strict', [CompletionResultType]::ParameterName, 'Explicitly disable strict mode (overrides env + argv[0])')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Emit shell completion scripts')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rusty-pwgen;completions' {
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'rusty-pwgen;help' {
            [CompletionResult]::new('completions', 'completions', [CompletionResultType]::ParameterValue, 'Emit shell completion scripts')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'rusty-pwgen;help;completions' {
            break
        }
        'rusty-pwgen;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
