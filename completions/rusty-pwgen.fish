# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_rusty_pwgen_global_optspecs
	string join \n c/capitalize A/no-capitalize n/numerals 0/no-numerals y/symbols s/secure B/ambiguous v/no-vowels 1 C N/num-passwords= r/remove-chars= H/sha1= strict no-strict h/help V/version
end

function __fish_rusty_pwgen_needs_command
	# Figure out if the current invocation already has a command.
	set -l cmd (commandline -opc)
	set -e cmd[1]
	argparse -s (__fish_rusty_pwgen_global_optspecs) -- $cmd 2>/dev/null
	or return
	if set -q argv[1]
		# Also print the command, so this can be used to figure out what it is.
		echo $argv[1]
		return 1
	end
	return 0
end

function __fish_rusty_pwgen_using_subcommand
	set -l cmd (__fish_rusty_pwgen_needs_command)
	test -z "$cmd"
	and return 1
	contains -- $cmd[1] $argv
end

complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s N -l num-passwords -d 'Override count (wins over positional count)' -r
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s r -l remove-chars -d 'Drop these characters from the active set (implies `-s`)' -r
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s H -l sha1 -d 'Reproducible mode: SHA256(file ++ "#" ++ suffix) → ChaCha20Rng seed. WARNING: deterministic; not for high-value secrets' -r
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s c -l capitalize -d 'Capitalize sprinkle layer on (default for pronounceable mode)'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s A -l no-capitalize -d 'Capitalize sprinkle layer off'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s n -l numerals -d 'Numeral sprinkle layer on (default for pronounceable mode)'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s 0 -l no-numerals -d 'Numeral sprinkle layer off'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s y -l symbols -d 'Include symbols in the active character set'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s s -l secure -d 'Secure (random) mode — no phoneme constraints'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s B -l ambiguous -d 'Drop ambiguous characters (l 1 0 O I)'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s v -l no-vowels -d 'No vowels (implies `-s`)'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s 1 -d 'Force one password per line (no columnar output)'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s C -d 'Force columnar output regardless of TTY status'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -l strict -d 'Enable strict upstream-pwgen compat mode'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -l no-strict -d 'Explicitly disable strict mode (overrides env + argv[0])'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -s V -l version -d 'Print version'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -a "completions" -d 'Emit shell completion scripts'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_needs_command" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_using_subcommand completions" -s h -l help -d 'Print help'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_using_subcommand help; and not __fish_seen_subcommand_from completions help" -f -a "completions" -d 'Emit shell completion scripts'
complete -c rusty-pwgen -n "__fish_rusty_pwgen_using_subcommand help; and not __fish_seen_subcommand_from completions help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
