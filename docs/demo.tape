# The README demo. Run from the repository root after `cargo build --release`:
#   vhs docs/demo.tape
# Works in a fresh temporary folder and touches nothing else.

Output docs/demo.gif

Set Shell "bash"
Set FontSize 32
Set Width 2200
Set Height 700
Set Padding 48
Set TypingSpeed 35ms
Set Theme "Catppuccin Mocha"

Hide
Type `export PATH="$PWD/target/release:$PATH" TZ=Europe/Helsinki && cd "$(mktemp -d)"`
Enter
Type `stamps() { stat -c '%n|%x|%y' "$@" | awk -F'|' '{ printf "%-10s accessed %s   modified %s\n", $1, substr($2, 1, 19), substr($3, 1, 19) }'; }`
Enter
Type `export PS1='\[\e[1;35m\]rtouch\[\e[0m\] $ ' && clear`
Enter
Sleep 500ms
Show

Type "# stamps: stat, cut to the second"
Enter
Sleep 800ms
Type "rtouch notes.txt && stamps notes.txt"
Enter
Sleep 2s
Type `rtouch -d "2024-12-25 12:00:00" notes.txt && stamps notes.txt`
Enter
Sleep 2500ms
Type `rtouch -a -d "2020-01-01 08:00:00" notes.txt && stamps notes.txt`
Enter
Sleep 2500ms
Type "rtouch -r notes.txt copy.txt && stamps notes.txt copy.txt"
Enter
Sleep 2500ms
Type "rtouch -c ghost.txt && ls ghost.txt"
Enter
Sleep 3s
