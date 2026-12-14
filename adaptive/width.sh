# Source after Starship initialization in Bash or Zsh.
if [ -n "${ZSH_VERSION-}" ]; then
    _moonlit_dir=${${(%):-%x}:A:h:h}
else
    _moonlit_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P) || return
    case "$OSTYPE" in
        msys*) _moonlit_dir=$(cygpath -m "$_moonlit_dir") || return ;;
    esac
fi

_moonlit_width() {
    case "${STARSHIP_CONFIG-}" in
        ""|"$_moonlit_dir/starship.toml"|"$_moonlit_dir/moonlit/medium.toml"|"$_moonlit_dir/moonlit/compact.toml") ;;
        *) return 0 ;;
    esac
    local width=${COLUMNS:-0}
    if [ "$width" -le 0 ] || [ "$width" -ge 90 ]; then
        export STARSHIP_CONFIG="$_moonlit_dir/starship.toml"
    elif [ "$width" -ge 64 ]; then
        export STARSHIP_CONFIG="$_moonlit_dir/moonlit/medium.toml"
    else
        export STARSHIP_CONFIG="$_moonlit_dir/moonlit/compact.toml"
    fi
}

if [ -n "${ZSH_VERSION-}" ]; then
    autoload -Uz add-zsh-hook
    add-zsh-hook precmd _moonlit_width
elif [ -z "${starship_precmd_user_func-}" ]; then
    starship_precmd_user_func=_moonlit_width
elif [ "$starship_precmd_user_func" != _moonlit_width ]; then
    echo 'Existing Starship pre-command hook detected; leaving it unchanged.' >&2
fi
