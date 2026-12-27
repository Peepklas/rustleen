# How to contribute

**English** · [Español](CONTRIBUTING.es.md) · [Português](CONTRIBUTING.pt-BR.md)

Thanks for wanting to make RUSTLEEN better. To post here you need a GitHub account, which is free. You can write in Spanish, English, or Portuguese.

## Report a bug

First check whether it [has already been reported](https://github.com/Peepklas/rustleen/issues). If not, [fill out the form](https://github.com/Peepklas/rustleen/issues/new/choose): it asks for the version, what happened, and how to reproduce it.

Before attaching a screenshot or your settings, cover anything you don't want to show. They reveal your apps, your notes, and your window titles, and issues are public.

If it's a security flaw, report it privately: [SECURITY.md](SECURITY.md) explains how.

## Request a feature

Use the same form and describe what you want to achieve, as well as how you picture it. Features get added if they help many people without making the app heavier.

## Send a change

1. If it's a big one, bring it up in an issue first. That way you don't spend time on something that can't be merged.
2. Make your own copy of the project (*fork*), and make the change there.
3. Check that this finishes with no warnings:

   ```
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test -- --test-threads=1
   ```

4. Send the *pull request*. Explain what changes and how you tested it, and add a screenshot if something looks different.

When you write code:

- The code is in Spanish: names and comments.
- Text that people see is also written in Spanish, inside `tr(…)`, and its translation goes in `src/idiomas/en.txt` and `src/idiomas/pt.txt`. The tests tell you if one is missing.
- No new packages without talking about it first. Each one is more weight and one more door to guard.
- The app doesn't spy. Changes that send people's data anywhere aren't accepted.
- Anything that comes from the internet, or from someone else's file, can contain anything: put a limit on it and check it before using it.

[docs/CODIGO.en.md](docs/CODIGO.en.md) explains how the program is organized.

## Translate

Translations are in the `src/idiomas` folder: one file per language, with one line per string. To fix one, change its line and send the change. You don't need to know how to code.

To add a language, bring it up in an issue first. Besides its file, you need to add the names of the days and months, and the ready-made widgets. [docs/CODIGO.en.md](docs/CODIGO.en.md#languages) explains how.

## Who owns what you send

What you send is still yours. By sending it, you confirm that you made it, or that you have permission to share it, and you accept two things:

- that it's published under the project's license, the [GPL](LICENSE) 3 or later;
- that Peepklas, the author of RUSTLEEN, can also publish it under other terms, for example in an app store.
