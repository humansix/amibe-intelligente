"""Cleans parts of Claire-Dialogue-French (OpenLLM-France, CC BY-NC-SA 4.0) for experiment 49, as the plays of
experiment 48 are cleaned.

    hf download OpenLLM-France/Claire-Dialogue-French-0.1 --repo-type dataset \
        --include "FR/TheatreClassique/train.txt" --include "FR/ESLO_interview/train.txt" ... \
        --local-dir target/data/claire   # needs a Hugging Face account that accepted the dataset's terms
    python3 examples/reading/claire.py

Claire gives one turn a line, "[SPEAKER:] what is said", and an empty line between conversations. Each turn begins
here with the turn mark "qq", in place of the speaker; tags such as [NOISE], [LAUGHTER] or [PII] (a name taken out)
are cut; the rest is cleaned as the plays are (examples/reading/plays.py). Each conversation is written on a line of
its own, in target/data/claire/clean/<part>.txt.
"""

import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
from plays import MARK, ALPHABET, said  # noqa: E402

PARTS = ["TheatreClassique", "TheatreGratuit", "ESLO_interview", "TCOF_adults", "CFPP"]
SPEAKER = re.compile(r"^\s*\[[^\]]*:\]\s*")
TAG = re.compile(r"\[[^\]]*\]")


def conversations(text):
    """Each conversation as its turns, cleaned; empty turns left out."""
    for block in re.split(r"\n\s*\n", text):
        turns = []
        for line in block.split("\n"):
            if not SPEAKER.match(line):
                continue
            turn = said(TAG.sub(" ", SPEAKER.sub("", line)))
            if turn:
                turns.append(turn)
        if len(turns) >= 2:
            yield turns


def main():
    os.makedirs("target/data/claire/clean", exist_ok=True)
    for part in sys.argv[1:] or PARTS:
        text = open(f"target/data/claire/FR/{part}/train.txt", encoding="utf-8").read()
        lines = [" ".join(f"{MARK} {turn}" for turn in turns) for turns in conversations(text)]
        for line in lines:
            assert all(c in ALPHABET for c in line)
        with open(f"target/data/claire/clean/{part}.txt", "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")
        turns = sum(line.count(MARK + " ") for line in lines)
        print(f"{part}: {len(lines)} conversations, {turns} turns, {sum(map(len, lines))} letters")


if __name__ == "__main__":
    main()
