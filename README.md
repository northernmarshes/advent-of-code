## Score

|Year|Stars|Language|
|:--:|:--:|:--:|
|2026|$\color{#ffff66}\large{\textbf{3☆}}$ /24☆|Rust|
|2025|$\color{#ffff66}\large{\textbf{15☆}}$ /24☆|Python|
|2024|$\color{#ffff66}\large{\textbf{10☆}}$ /50☆|Python|
|2023|$\color{#ffff66}\large{\textbf{5☆}}$ /50☆|Rust|
|2022|$\color{#ffff66}\large{\textbf{17☆}}$ /50☆|Rust|
|2021|$\color{#ffff66}\large{\textbf{5☆}}$ /50☆|Bash|
|2020|$\color{#ffff66}\large{\textbf{0☆}}$ /50☆|C|
|2019|||
|2018|||
|2017|||
|2016|||
|2015|||

#### Total stars: $\color{#ffff66}\large{\textbf{55☆}}$

## Automation

The "newday" script creates a project for a new day. It's messy so use it on your own risk and feel free to adapt it to your own needs. It uses [aoc-cli](https://github.com/scarvalhojr/aoc-cli) as a dependency to fetch the puzzle and the input data. It supports languages listed in the scripts directory.

### Example

```bash
./newday rust 2023 05
```

## "Bloopers"

2026-03-02

```Python

print(f"A tachyon beam is split a total of {part_01(parse_data(input_file))} times.")


def part_02(data):
    """
    Part 2 logic. Spent lots of time reading about graphs and trees, went crazy
    for a while trying to figure it out. Eventually, looking at Yang Hui's triangle,
    it struck me how simple the problem actually was. I used only lists and no
    recursion which may be considered brutish way to do it and yet it allows the code
    to calculate 422102272495018 different paths in just 90 milliseconds.
    """

    count = 0
    split = 0

    # Simulating the beam
```
