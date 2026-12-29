"""Downloads the books of experiments 32 and 33 from Project Gutenberg and cleans them into target/texts.

    python3 examples/reading/texts.py [book numbers]

All are in the public domain: their authors died between 1874 and 1930. What Project Gutenberg adds at the start and
at the end is cut, with a few thousand letters of front and back matter. Letters are made lower-case; accents are kept;
'!', '?', ';' and ':' become full stops; dashes become spaces; all else but the 43 signs of the alphabet is dropped.
"""

import os
import re
import sys
import urllib.request

BOOKS = {
    # Practice: settings were chosen on these.
    "4791": "Jules Verne, Voyage au centre de la Terre",
    "12993": "Comtesse de Ségur, Un bon petit diable",
    "2852": "Arthur Conan Doyle, The Hound of the Baskervilles",
    "1874": "E. Nesbit, The Railway Children",
    # Rehearsal: a reviewer tried rivals on these, and the predictions were written after a run on them.
    "799": "Jules Verne, De la Terre à la Lune",
    "5126": "Jules Verne, Robur le conquérant",
    "15059": "Comtesse de Ségur, Les petites filles modèles",
    "12783": "Comtesse de Ségur, Les mémoires d'un âne",
    "2097": "Arthur Conan Doyle, The Sign of the Four",
    "3289": "Arthur Conan Doyle, The Valley of Fear",
    "479": "Frances Hodgson Burnett, Little Lord Fauntleroy",
    "778": "E. Nesbit, Five Children and It",
    # Official: read only once the predictions were written.
    "800": "Jules Verne, Le tour du monde en quatre-vingts jours",
    "4548": "Jules Verne, Cinq semaines en ballon",
    "15058": "Comtesse de Ségur, Les malheurs de Sophie",
    "15057": "Comtesse de Ségur, Les vacances",
    "139": "Arthur Conan Doyle, The Lost World",
    "903": "Arthur Conan Doyle, The White Company",
    "113": "Frances Hodgson Burnett, The Secret Garden",
    "146": "Frances Hodgson Burnett, A Little Princess",
    # Official for experiment 33, which used all the books above for practice and rehearsal.
    "5097": "Jules Verne, Vingt mille lieues sous les mers",
    "14287": "Jules Verne, L'île mystérieuse",
    "13456": "Comtesse de Ségur, Les deux nigauds",
    "12979": "Comtesse de Ségur, Le général Dourakine",
    "244": "Arthur Conan Doyle, A Study in Scarlet",
    "108": "Arthur Conan Doyle, The Return of Sherlock Holmes",
    "770": "E. Nesbit, The Story of the Treasure Seekers",
    "836": "E. Nesbit, The Phoenix and the Carpet",
}
ALPHABET = "abcdefghijklmnopqrstuvwxyzéèêàâçùûîôëïœ .,'"


def clean(text):
    start = re.search(r"\*\*\* ?START OF[^\n]*\n", text)
    end = re.search(r"\*\*\* ?END OF", text)
    text = text[start.end() : end.start()].lower()
    for a, b in [("’", "'"), ("‘", "'"), ("æ", "ae"), ("«", " "), ("»", " ")]:
        text = text.replace(a, b)
    text = re.sub(r"[!?;:]", ".", text)
    text = re.sub(r"[\-—–_]", " ", text)
    text = "".join(c if c in ALPHABET else (" " if c.isspace() else "") for c in text)
    text = re.sub(r" +", " ", text)
    text = re.sub(r"\. ?\.( ?\.)*", ".", text).strip()
    text = re.sub(r"end of (the )?project gutenberg.*$", "", text).strip()
    # Front matter, some of it in English in the French books, then back matter.
    text = text[max(3000, len(text) // 25) :]
    text = text[text.index(". ") + 2 : len(text) - 1500]
    return text[: text.rindex(".") + 1]


def main():
    os.makedirs("target/texts", exist_ok=True)
    wanted = sys.argv[1:] or list(BOOKS)
    for number in wanted:
        title = BOOKS[number]
        url = f"https://www.gutenberg.org/cache/epub/{number}/pg{number}.txt"
        request = urllib.request.Request(url, headers={"User-Agent": "text-fetch/1.0"})
        text = urllib.request.urlopen(request, timeout=120).read().decode("utf-8", "replace")
        cleaned = clean(text)
        assert not re.search(r"gutenberg|http|www\.", cleaned), number
        assert "produced by" not in cleaned[:3000], number
        with open(f"target/texts/{number}.txt", "w", encoding="utf-8") as f:
            f.write(cleaned)
        print(f"{number:>6} {len(cleaned):>8} letters  {title}")


if __name__ == "__main__":
    main()
