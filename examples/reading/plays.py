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
# A direction right after the name, then a full stop, a colon or two dashes.
AFTER = r"(?:\s*[\[(][^\])]*[\])])?\s*(?:\.|:|--|—)?"
OWN_LINE = re.compile(rf"^\s*(?:{NAME}{AFTER}|-\s+[^-]{{2,40}}\s+-)\s*$")
# On the same line as what is said: after a full stop, a colon or dashes, or after a direction.
SAME_LINE = re.compile(rf"^\s*({NAME})(?:\s*[\[(][^\])]*[\])]\s*(?:\.|:|--|—)?|\s*(?:\.|:|--|—))\s+(\S.*)$")
HEADING = re.compile(r"^\s*(ACTE|ACT|SCÈNE|SCENE|SC\.)\b", re.I)
# The end of the play: notes and appendices after it are cut.
END = re.compile(r"^\s*(FIN|THE END|END OF THE PLAY|NOTES)\b\.?\s*$")


def body(text):
    """What Project Gutenberg adds at the start and at the end is cut."""
    start = re.search(r"\*\*\* ?START OF[^\n]*\n", text)
    end = re.search(r"\*\*\* ?END OF", text)
    return text[start.end() : end.start()]


def turns(text):
    """The play as turns: a mark, then what the character says, directions cut."""
    out = []
    speech = []
    started = False
    for line in body(text).split("\n"):
        if started and END.match(line):
            break
        if HEADING.match(line):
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
        # Directions in brackets, parentheses or underscores.
        turn = re.sub(r"\[[^\]]*\]|\([^)]*\)|_[^_]*_", " ", turn)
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
    return re.sub(r"\. ?\.( ?\.)*", ".", text).strip()


def clean(text):
    lines = [MARK + " " + s for s in (said(t) for t in turns(text)) if s]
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
        play, count = clean(text)
        assert all(c in ALPHABET for c in play)
        with open(f"target/plays/clean/{number}.txt", "w", encoding="utf-8") as f:
            f.write(play)
        print(f"{number}: {PLAYS.get(number, '?')}: {count} turns, {len(play)} letters")


if __name__ == "__main__":
    main()
