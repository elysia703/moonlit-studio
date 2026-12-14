# Fish emits fish_prompt before rendering each interactive prompt.
function __moonlit_width --on-event fish_prompt
    set -l base "$HOME/.config"
    if set -q STARSHIP_CONFIG; and not contains -- "$STARSHIP_CONFIG" "" "$base/starship.toml" "$base/moonlit/medium.toml" "$base/moonlit/compact.toml"
        return
    end
    if not set -q COLUMNS; or test "$COLUMNS" -le 0; or test "$COLUMNS" -ge 90
        set -gx STARSHIP_CONFIG "$base/starship.toml"
    else if test "$COLUMNS" -ge 64
        set -gx STARSHIP_CONFIG "$base/moonlit/medium.toml"
    else
        set -gx STARSHIP_CONFIG "$base/moonlit/compact.toml"
    end
end
