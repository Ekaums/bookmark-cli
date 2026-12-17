# bookmark-cli

## User-level requirements
- Add a bookmark: a tag associated w/ a dir
- Jump to a bookmark
- List bookmarks
- Delete bookmarks
- Search bookmarks

- Nicer user error messages (not panicking)
- Add functionality for saving files? which are opened when navigated to

- Debug log


## Engineering requirements
- ✅ Intake/validate cli parsing (clap)

- Validate args: 
    ✅ paths exist (adding bookmarks)
    tags exist (jumping/deleting bookmarks)
    don't add duplicate tags (adding bookmarks)

- Save the bookmarks somewhere, persist across calls

- How to handle dangling tags (fp moves?)

- Unit tests


## TODO
- Refactor into seperate files


Similar thing
https://github.com/iced-penguin/bookmark-cli


