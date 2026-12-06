# Add this to .bashrc
# source "$HOME/.config/scuttler/scuttle.sh"

cd() {
    if [ $# -eq 1 ] && [[ "$1" == @* ]]; then
        local destination

        destination=$(scuttler "${1#@}") || return 1

        [ -n "$destination" ] || return 1

        builtin cd -- "$destination" || return 1

        # Print new current dir
        pwd
    else
        builtin cd "$@"
    fi
}

_scuttler_complete() {
    local cur search path loc fav

    cur="${COMP_WORDS[COMP_CWORD]}"
    COMPREPLY=()

    # @location completion
    if [[ "$cur" == @* ]]; then
        search="${cur#@}"

        while IFS= read -r loc; do
            case "$loc" in
                loc:*)
                    fav="${loc#loc:}"
                    COMPREPLY+=("@$fav")
                    ;;
            esac
        done < <(scuttler --complete "$search" 2>/dev/null)

    else
        # Filesystem completion
        while IFS= read -r path; do
            if [ -d "$path" ]; then
                COMPREPLY+=("$path/")
            else
                COMPREPLY+=("$path")
            fi
        done < <(compgen -f -- "$cur")
    fi

    return 0
}

# Register completion for the cd wrapper
complete -o filenames -F _scuttler_complete cd

