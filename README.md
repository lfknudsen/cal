# Cal

Prints a calendar view of the current month to the terminal.
You can also specify a month and year to show instead.
Shows week-numbers.

<p style="text-align:center">
    <img src="example.png" alt="Screenshot of the programme's output"/>
</p>

## Setup

If you have my [install](https://gitlab.com/lfknudsen/install) programme and are on Windows,
you can use the included Makefile:

```
make
```

Otherwise, execute the following command and move the new binary file in
`target/release` to a location on your PATH:
```
cargo build -r
```

## Usage

```
cal [<month> [<year>]]
```

If `month` and `year` are omitted, will print the current month and highlight the current day.\
Only the first three lettes of the month name are parsed.

To print usage information and exit, execute either of the following:
```
cal -h
```

```
cal --help
```

#### Examples:
```
cal feb
```

```
cal december 2021
```