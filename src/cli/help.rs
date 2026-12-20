pub const HELP: &str = "\
Tessera — see where your disk space went.

USAGE:
    tessera [PATH]                 Open the GUI, optionally at PATH
    tessera [--shot <FILE>] [--views <N>] [PATH]
    tessera-cli scan <PATH> [OPTIONS]  Scan without a window and print a report
    tessera-cli --help | --version

GUI OPTIONS:
    --shot <FILE>        Render one frame, save it as PNG and exit
    --views <N>          Open with N treemap views (1, 2 or 4; default 1)

SCAN OPTIONS (tessera-cli):
    --json <FILE>        Write a JSON report of the whole tree
    --csv <FILE>         Write a CSV of files, largest first
    --html <FILE>        Write a self-contained HTML treemap report
    --snapshot <FILE>    Save a snapshot for instant reopening in the GUI
    --top <N>            Entries shown in the terminal report (default 20)
    --min-size <SIZE>    Ignore entries smaller than SIZE (e.g. 1mb, 500kb)
    --depth <N>          Limit the JSON tree depth (default: unlimited)
    --csv-limit <N>      Only export the N largest files to CSV (0 = all)
    --threads <N>        Scanner threads (default: logical CPU count)
    --one-file-system    Do not cross filesystem boundaries (Unix; no-op on Windows)
    --skip-hidden        Skip dot-prefixed entries
    --streams            Count NTFS alternate data streams (Windows, slower)

EXAMPLES:
    tessera ~/Downloads
    tessera-cli scan /var/log --json report.json --top 30
    tessera-cli scan C:\\ --csv files.csv --min-size 10mb

EXIT CODES:
    0                    Scan and every requested export succeeded
    1                    Missing path, scan failure or write failure
    2                    Argument error (unknown option, missing value)
    130                  Interrupted (Ctrl-C); reports are partial
";
