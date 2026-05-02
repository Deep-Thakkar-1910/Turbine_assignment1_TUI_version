# vhs demo.tape
# Run: vhs demo.tape -> produces demo.gif
# NOTE: For this recording the secret was temporarily hardcoded to 42
# in src/main.rs so the win screen plays out predictably.

Output demo.gif

Set FontSize 16
Set Width 900
Set Height 500
Set Theme "Catppuccin Mocha"
Set TypingSpeed 80ms
Set PlaybackSpeed 1.0

# Launch the prebuilt release binary
Type "./target/release/guessingTui"
Enter
Sleep 1500ms

# Narrowing in on the secret (42)
Type "50"
Sleep 300ms
Enter
Sleep 1100ms

Type "25"
Sleep 300ms
Enter
Sleep 1100ms

Type "37"
Sleep 300ms
Enter
Sleep 1100ms

Type "45"
Sleep 300ms
Enter
Sleep 1100ms

# Show input validation: out-of-range
Type "150"
Sleep 300ms
Enter
Sleep 1100ms

# Show input validation: invalid input
Type "abc"
Sleep 300ms
Enter
Sleep 1100ms

# Final guesses leading to the win
Type "40"
Sleep 300ms
Enter
Sleep 1100ms

Type "42"
Sleep 300ms
Enter
# Win banner blinks for ~2s before transitioning to the Won screen
Sleep 2800ms

# Won screen — navigate the menu
Sleep 800ms
Down
Sleep 700ms
Up
Sleep 700ms

# Play Again
Enter
Sleep 1500ms

# Quick second round, secret is still 42
Type "42"
Sleep 300ms
Enter
Sleep 2800ms

# Won screen again — pick Quit
Sleep 600ms
Down
Sleep 700ms
Enter
Sleep 600ms
