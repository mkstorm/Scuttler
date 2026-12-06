# About
A Cli tool written in rust to integrate with the `cd` command, to add quick access to saved locations
Its made to explore the capabilities of clap and for my own needs in my day to day terminal uses.

# Prerequisites
- The shell wrapper from the repository in `~/.config/scuttler/scuttle.sh`
- Bash shell.
  - Source the shell wrapper in `.bashrc`: `source "$HOME/.config/scuttler/scuttle.sh"`
- A locations file in `~/.config/scuttler/locations.txt`

# Features
All files are kept in: `~/.config/scuttler/`
It includes, Locations list and shell wrapper. The shell wrapper injects `scuttler` into the command by telling the shell to use scuttler for a syntax using `@`.

Call `scuttler` directly to interact with locations.

## Locations
The locations are a static list.
We can freely add and remove from the locations file.

## Navigation
The tool focuses on static locations as a way to get around quickly.

To `cd` into another directory, if a location is added, we can: `cd @"location"`.

![image](/images/navigation.png)

The tool will always look for a location before resolving a potential path.
The same goes for tab completions, it will try to autocomplete a location before local path. Though for the autocompletion for the locations to work, it is still needed to add the `@` before pressing tab.

# Improvements
- Add function to add/remove locations from CLI
- Add Piping handling.
- Add locations type e.g ssh location.
- ~Add completion~
- Add files as locations
- Add visited locations tracking
  - Add fzf support for locations
