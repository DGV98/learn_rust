# Misc

## VSCode

Set up in VS Code is a little different, you must add a cargo file for rust
analyzer to pick up what you have in non cargo projects.

In the cargo file, under bin, list your files that you are compiling, and
the analyzer will pick them up. Something like this:

```toml
bin = [
    { name = "temp_conversion", path = "temp_conversion.rs" },
    { name = "fib", path = "fib.rs" },
]
```

This will allow the analyzer to give you code completion.
You will also have to point the analyzer in your settings.json file in vscode
to the correct cargo file:

```json
	"rust-analyzer.linkedProjects": [
		"/workspaces/learn_rust/projects/chpt3/Cargo.toml",
	]
```

This are the steps needed for the analyzer to give you code completion and
intellisense.

## Neovim

**_Add the steps for neovim here_**
Will need to add markdown instructions for line wrapping (it will be good to add
it for portfolio site as well, to keep things consistent)
