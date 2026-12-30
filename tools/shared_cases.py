"""Find literal TeX test inputs shared by at least two local reference projects."""
import argparse
import ast
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REF = ROOT / "ref"
sources = defaultdict(dict)


def add(path, line, formula):
    if not isinstance(formula, str):
        return
    if "\x00" in formula or re.search(r"[\ud800-\udfff]", formula):
        return
    project = path.relative_to(REF).parts[0]
    # Keep meaningful control spaces and comments intact.
    key = formula.strip() if not formula.rstrip().endswith("\\") else formula.lstrip()
    if "%" not in key:
        key = re.sub(r"[ \t\r\n]+", " ", key)
    sources[key].setdefault(project, f"{path.relative_to(REF).as_posix()}:{line}")


def decode(literal):
    try:
        return ast.literal_eval(literal)
    except (SyntaxError, ValueError):
        return None


def collect(path):
    data = path.read_text(encoding="utf-8")
    if path.suffix == ".test":
        if data.startswith("<<< tex\n"):
            add(path, 2, data.split("\n", 1)[1].split("\n>>>")[0])
    elif path.suffix == ".tex":
        add(path, 1, data)
    elif path.suffix == ".txt":
        for i, line in enumerate(data.splitlines(), 1):
            if line.strip() and not line.startswith("#"):
                add(path, i, line)
    elif path.suffix == ".yaml":
        # KaTeX screenshot cases use top-level scalars or a nested tex field.
        lines = data.splitlines()
        for i, line in enumerate(lines):
            match = re.match(r"^([\w.-]+| +tex): +(.*)$", line)
            if not match:
                continue
            value = match[2].strip()
            if value.startswith(("|", ">")):
                block = []
                for item in lines[i + 1:]:
                    if item and len(item) - len(item.lstrip()) <= len(line) - len(line.lstrip()):
                        break
                    block.append(item.strip())
                value = "\n".join(block)
            elif value.startswith("'") and value.endswith("'"):
                value = value[1:-1].replace("''", "'")
            elif value.startswith('"'):
                value = decode(value)
            add(path, i + 1, value)
    elif path.suffix == ".py":
        for call in ast.walk(ast.parse(data)):
            if not isinstance(call, ast.Call) or not call.args:
                continue
            name = ast.unparse(call.func)
            arg = call.args[0]
            if not isinstance(arg, ast.Constant):
                continue
            if name in {"pytest.param", "walk", "convert", "tokenize"}:
                add(path, arg.lineno, arg.value)
            elif name == "pytest.mark.parametrize" and len(call.args) > 1:
                items = call.args[1]
                if arg.value in {"latex", "expression", "formula"} and isinstance(items, (ast.List, ast.Tuple)):
                    for item in items.elts:
                        if isinstance(item, ast.Constant):
                            add(path, item.lineno, item.value)
    elif path.suffix == ".rs":
        for m in re.finditer(r'(?:r(\#*)"(.*?)"\1|"(?:\\.|[^"\\\n])*")', data, re.S):
            before = data[max(0, m.start()-120):m.start()]
            if before.endswith("@") or "//" in before.split("\n")[-1]:
                continue
            if re.search(
                r'(?:\b(?:parse\w*|convert\w*|render\w*|assert_(?!eq|ne|matches|snapshot)\w+'
                r'|cmd_args|lex|tokenize|test\w*|check\w*|math|latex\w*)!?\(\s*'
                r'|\b(?:input|src|source|latex|tex|formula|expr|math|code|s)\s*=\s*'
                r'|\b(?:for (?:input|tex|case|expr|formula) in|let (?:cases|formulas|inputs|expressions) = &?)\s*\[[^;\]]*)$',
                before,
            ):
                value = m[2] if m[1] is not None else decode(m[0])
                add(path, data.count("\n", 0, m.start()) + 1, value)
    elif path.suffix == ".ts":
        call = r'(?:tex2mml|expectTexError|expect|getParsed|getMathML|renderToString|parseTree|toParseLike|toBuildLike|katex\.render|String\.raw)\s*\(?\s*'
        prefix = call if "MathJax-src" in path.parts else call + r'|(?:const|let|var)\s+\w+\s*=\s*|(?:^|[\[,])\s*(?=r?`|["`]\\\\)'
        for m in re.finditer(r"(?:" + prefix + r""")(r?`[^`]*`|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*')""", data, re.M):
            if "//" in data[data.rfind("\n", 0, m.start()) + 1:m.start()]:
                continue
            lit = m[1]
            value = lit[lit.index("`")+1:-1] if lit.endswith("`") else decode(lit)
            if value is not None and "$"+"{" not in value and not data[m.end():].lstrip().startswith("+"):
                add(path, data.count("\n", 0, m.start()) + 1, value)


for glob in (
    "KaTeX/test/*spec.ts", "KaTeX/test/screenshotter/ss_data.yaml",
    "MathJax-src/testsuite/tests/input/tex/**/*.ts",
    "RaTeX/tests/golden/test_case*.txt", "RaTeX/tools/*compare/test_cases*.txt",
    "RaTeX/scripts/test-formulas.txt", "RaTeX/crates/*/src/*tests.rs",
    "RaTeX/crates/*/tests/*.rs", "latex2mathml/tests/test_*.py",
    "mitex/crates/*/tests/**/*.rs", "tex2math/src/tests/**/*.rs",
    "tex2math/tests/**/*.rs", "tex2math/tests/**/*.tex", "texmath/test/**/*.test",
):
    files = sorted(REF.glob(glob))
    if not files:
        raise SystemExit(f"Missing reference files: {glob}")
    for path in files:
        collect(path)

# Ignore math whitespace only between whole tokens. Preserve literal spaces
# in escaped spaces, text, dimensions, comments and macro definitions.
def tokens(formula):
    if re.search(
        r"%|\\(?:text\w*|mbox|operatorname|def|ce|pu|above|genfrac|kern|rule|hspace|verb)\b|\\ |\d\s+\d|\\\\\s+\[",
        formula,
    ):
        return (formula,)
    return tuple(re.findall(r"\\[a-zA-Z@]+|\\.|[^ \t\r\n]", formula))


groups = defaultdict(dict)
for formula, projects in sources.items():
    groups[tokens(formula)].update(projects)

shared = {}
for formula, projects in sorted(sources.items()):
    matches = groups[tokens(formula)] | projects
    if len(matches) >= 2:
        key = formula.replace("\n", "␊").replace("\t", "␉")
        shared[key or "␀"] = matches

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--check", action="store_true", help="report missing inputs or source projects")
if parser.parse_args().check:
    rows = (ROOT / "tests/grammar/shared.tsv").read_text(encoding="utf-8").splitlines()
    covered = {}
    for row in rows:
        _, names, source = row.split("\t")
        covered[source] = set(names.split(","))
    missing = 0
    for key, projects in shared.items():
        if projects.keys() != covered.get(key, set()):
            print(key, *projects.values(), sep="\t")
            missing += 1
    for key in sorted(covered.keys() - shared.keys()):
        print(f"Recheck sources: {key}")
        missing += 1
    print(f"{len(shared)} shared inputs, {missing} missing or changed")
    raise SystemExit(bool(missing))
for key, projects in shared.items():
    print(key, *sorted(projects.values()), sep="\t")
