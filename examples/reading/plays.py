"""Downloads the plays of experiment 48 from Project Gutenberg and cleans them into target/plays/clean.

    python3 examples/reading/plays.py [play numbers]

All are in the public domain. Each turn of a play begins with the turn mark "qq", in place of the name of the character
who speaks: SPIN is never told who speaks, only that a turn begins. Stage directions in brackets, parentheses or
underscores, headings of acts and scenes, and what Project Gutenberg adds at the start and at the end are cut. The
rest is cleaned as the books of experiments 32 on are (examples/reading/texts.py): lower-case, the 43 signs.
"""

import os
import re
import sys
import urllib.request

PLAYS = {
    # French.
    "6318": "Molière, L'Avare",
    "5130": "Molière, Don Juan",
    "20498": "Molière, Le Médecin malgré lui",
    "20577": "Beaumarchais, Le Mariage de Figaro",
    "34841": "Beaumarchais, La Mère coupable",
    "36826": "Beaumarchais, Le Barbier de Séville",
    "1256": "Rostand, Cyrano de Bergerac",
    "20246": "Musset, Comédies I",
    # English.
    "844": "Wilde, The Importance of Being Earnest",
    "885": "Wilde, An Ideal Husband",
    "3825": "Shaw, Pygmalion",
    "3618": "Shaw, Arms and the Man",
    "1240": "Synge, The Playboy of the Western World",
    "3490": "Barrie, The Admirable Crichton",
    "24761": "Sheridan, The Rivals",
    "383": "Goldsmith, She Stoops to Conquer",
}
MARK = "qq"
ALPHABET = "abcdefghijklmnopqrstuvwxyzéèêàâçùûîôëïœ .,'"

UPPER = "A-ZÀÂÇÉÈÊËÎÏÔÙÛÜŒ"
# A name: words in capitals, maybe after a title in small letters (Sheridan's "Mrs. MALAPROP", "Sir ANTHONY").
NAME = rf"(?:(?:Mr|Mrs|Miss|Sir|Lady|Lord|Dr|Capt)\.?\s+)?[{UPPER}][{UPPER}'’\-\.]+(?:\s+[{UPPER}][{UPPER}'’\-\.]*)*"
# Directions right after the name: in brackets, parentheses or underscores, maybe after a comma.
DIRECTION = r"(?:\s*,?\s*(?:\[[^\]]*\]|\([^)]*\)|_[^_]*_))"
# Then a full stop, a colon or two dashes.
AFTER = rf"{DIRECTION}*\s*(?:\.|:|--|—)?"
OWN_LINE = re.compile(rf"^\s*(?:{NAME}{AFTER}|-\s+[^-]{{2,40}}\s+-)\s*$")
# On the same line as what is said: after a full stop, a colon or dashes, or after a direction; or a direction in
# brackets left open onto the next lines.
SAME_LINE = re.compile(
    rf"^\s*({NAME})(?:{DIRECTION}+\s*(?:\.|:|--|—)?\s+|\s*(?:\.|:|--|—)\s+|\s*,?\s*(?=[\[(_][^\])_]*$))(\S.*)$"
)
HEADING = re.compile(r"^\s*_?(ACTE|ACT|SCÈNE|SCENE|SC\.)\b", re.I)
# A line wholly in underscores, inside a turn: a direction.
UNDERLINED = re.compile(r"^\s*_[^_]*_\W*$")
# The first act or scene, in capitals or as the play writes it.
FIRST = re.compile(r"^\s*(ACTE|ACT|SCÈNE|SCENE|Acte|Scène)\b")
# Plays whose table of contents or preface holds such a heading: the line where the play begins, and which time it
# is met.
STARTS = {
    "20577": ("ACTE PREMIER.", 1),
    "844": ("SCENE", 1),
    "885": ("SCENE", 1),
    "3618": ("ACT I", 2),
    "1240": ("ACT I.", 2),
    "24761": ("ACT I", 1),
}
# The end of the play: notes and appendices after it are cut.
END = re.compile(r"^\s*(FIN|THE END|END OF THE PLAY|NOTES)\b[.:]?\s*$")


def body(text):
    """What Project Gutenberg adds at the start and at the end is cut."""
    start = re.search(r"\*\*\* ?START OF[^\n]*\n", text)
    end = re.search(r"\*\*\* ?END OF", text)
    return text[start.end() : end.start()]


def turns(text, number):
    """The play as turns: a mark, then what the character says, directions cut."""
    out = []
    speech = []
    started = False
    lines = body(text).split("\n")
    # The play begins at its first act or scene: prefaces, notes, lists of characters and tables of contents before
    # are cut. Where a table of contents or a preface holds such a heading, the line where the play begins is told.
    told = STARTS.get(number)
    if told:
        text_line, nth = told
        found = [i for i, line in enumerate(lines) if line.strip() == text_line]
        first = found[nth - 1]
    else:
        first = next((i for i, line in enumerate(lines) if FIRST.match(line)), 0)
    # A direction in underscores begun on a line of its own and not closed there runs until a line that closes it.
    hidden = False
    for line in lines[first:]:
        if hidden:
            hidden = "_" not in line
            continue
        if started and END.match(line):
            break
        if HEADING.match(line):
            continue
        if started and (UNDERLINED.match(line) or (line.strip().startswith("_") and line.count("_") == 1)):
            hidden = not UNDERLINED.match(line)
            continue
        if OWN_LINE.match(line) and line.strip() and not line.strip().islower():
            if started and speech:
                out.append(" ".join(speech))
            speech = []
            started = True
            continue
        same = SAME_LINE.match(line)
        if same and len(same.group(1)) >= 3:
            if started and speech:
                out.append(" ".join(speech))
            speech = [same.group(2)]
            started = True
            continue
        if started and line.strip():
            speech.append(line.strip())
    if speech:
        out.append(" ".join(speech))
    kept = []
    for turn in out:
        # Directions in brackets or parentheses, and in underscores at the start of a turn; words in underscores
        # elsewhere are said, in italics.
        turn = re.sub(r"\[[^\]]*\]|\([^)]*\)", " ", turn)
        turn = re.sub(r"^\s*(?:_[^_]*_\W*)+", " ", turn)
        turn = turn.replace("_", "")
        turn = re.sub(r"\s+", " ", turn).strip()
        if turn:
            kept.append(turn)
    return kept


def said(turn):
    """A turn cleaned as the books are (examples/reading/texts.py), with nothing cut."""
    text = turn.lower()
    for a, b in [("’", "'"), ("‘", "'"), ("æ", "ae"), ("«", " "), ("»", " ")]:
        text = text.replace(a, b)
    text = re.sub(r"[!?;:]", ".", text)
    text = re.sub(r"[\-—–_]", " ", text)
    text = "".join(c if c in ALPHABET else (" " if c.isspace() else "") for c in text)
    text = re.sub(r" +", " ", text)
    # A turn begins with a word, not with the sign left by a direction cut.
    return re.sub(r"\. ?\.( ?\.)*", ".", text).strip().lstrip(".,' ").strip()


def clean(text, number):
    lines = [MARK + " " + s for s in (said(t) for t in turns(text, number)) if s]
    return " ".join(lines), len(lines)


def main():
    wanted = sys.argv[1:] or list(PLAYS)
    os.makedirs("target/plays/clean", exist_ok=True)
    for number in wanted:
        raw = f"target/plays/{number}.txt"
        if not os.path.exists(raw):
            url = f"https://www.gutenberg.org/ebooks/{number}.txt.utf-8"
            with urllib.request.urlopen(url) as response:
                open(raw, "wb").write(response.read())
        text = open(raw, encoding="utf-8").read()
        play, count = clean(text, number)
        assert all(c in ALPHABET for c in play)
        with open(f"target/plays/clean/{number}.txt", "w", encoding="utf-8") as f:
            f.write(play)
        print(f"{number}: {PLAYS.get(number, '?')}: {count} turns, {len(play)} letters")


if __name__ == "__main__":
    main()
