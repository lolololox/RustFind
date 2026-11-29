# RustFind

**RustFind** is a lightweight file and folder search utility for Windows 11, designed to quickly find items across all available drives.

## Features

- **System-wide search** - search for files and folders across all available drives.
- **Fast indexed search** - build a search index once and use it to perform searches almost instantly.
- **Flexible search queries** - use logical operators:
  - `|` — OR: matches either condition.
  - `&` — AND: matches both conditions.
- **No administrator privileges required** - runs without needing elevated permissions.
- **Portable** — distributed as a standalone executable. No additional files or installation required.

## Requirements

- Windows 11

## Usage

1. Download the latest `RustFind.exe` from the Releases page.
2. Run the executable.
3. Build the search index.
4. Enter your search query and browse the results.

### Search examples

```text
documents | pictures
```
Finds items matching either `documents` or `pictures`.

```text
documents & backup
```
Finds items matching both `documents` and `backup`.

## Notes and limitations

- Search speed depends on the size of the indexed data.
- Initial indexing may take some time, depending on the number of files and folders.
- RustFind currently supports Windows 11 only.
- Indexing time maybe 9-197 seconds, I do not know why, but it is true.

## License

This project is licensed under the [MIT License](LICENSE).
