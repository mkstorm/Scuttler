# Add this to .bashrc
# source "$HOME/.config/scuttler/scuttle.sh"

cd() {
    if [ $# -eq 1 ] && [[ "$1" == @* ]]; then
        local destination

        destination=$(scuttler "${1#@}") || return 1

        [ -n "$destination" ] || return 1

        builtin cd -- "$destination"

        # Print new current dir
        pwd
    else
        builtin cd "$@"
    fi
}


#_cw_complete() {
#    local cur
#    cur="${COMP_WORDS[COMP_CWORD]}"

#    COMPREPLY=()

    #Filesystem: files + directories
#    while IFS= read -r path; do
#       if [ -d "$path" ]; then
#           COMPREPLY+=("$path/")  # add trailing slash for directories
#       else
#            COMPREPLY+=("$path")   # keep files as-is
#        fi
#    done < <(compgen -f -- "$cur")

    #Favourites from Rust binary
#    while IFS= read -r fav; do
#        case "$fav" in
#            fav:*)
#                fav="${fav#fav:}"
#                COMPREPLY+=("$fav")   # NEVER add slash
#                ;;
#        esac
#    done < <(command -p cw --complete "$cur" 2>/dev/null)
#}


# Bind it to your cw function
#complete -o nospace -F _cw_complete cw
