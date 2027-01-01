class _textwrap_:
    def morceaux(text):
        r = []
        for n, mot in enumerate(text.split()):
            if n:
                r.append(" ")
            debut = 0
            for k in range(2, len(mot) - 2):
                avant = mot[k - 1].isalpha() and (mot[k - 2].isalpha() or mot[k - 2] == "-" and k > 2 and mot[k - 3].isalpha())
                suite = mot[k + 1].isalpha() and (mot[k + 2].isalpha() or mot[k + 2] == "-" and k + 3 < len(mot) and mot[k + 3].isalpha())
                if mot[k] == "-" and avant and suite:
                    r.append(mot[debut:k + 1])
                    debut = k + 1
            r.append(mot[debut:])
        return r

    def wrap(text, width=70, initial_indent="", subsequent_indent="", break_long_words=True, **reste):
        lignes, l = [], _textwrap_.morceaux(text)[::-1]
        while l:
            retrait = subsequent_indent if lignes else initial_indent
            place, ligne, plein = width - len(retrait), "", False
            if l[-1] == " " and lignes:
                l.pop()
            while l and len(ligne) + len(l[-1]) <= place:
                ligne += l.pop()
            if l and len(l[-1]) > place:
                k = place - len(ligne)
                plein = k == 0 and break_long_words
                if break_long_words:
                    ligne, l[-1] = ligne + l[-1][:k], l[-1][k:]
                elif not ligne:
                    ligne = l.pop()
            if ligne.strip():
                lignes.append(retrait + (ligne if plein else ligne.rstrip()))
        return lignes

    def fill(text, width=70, **reste):
        return "\n".join(_textwrap_.wrap(text, width, **reste))

    def shorten(text, width, placeholder=" [...]", **reste):
        mots = text.split()
        if len(" ".join(mots)) <= width:
            return " ".join(mots)
        while mots and len(" ".join(mots)) + len(placeholder) > width:
            mots.pop()
        return " ".join(mots) + placeholder if mots else placeholder.strip()

    def dedent(text):
        lignes = text.split("\n")
        retraits = [len(l) - len(l.lstrip()) for l in lignes if l.strip()]
        k = min(retraits) if retraits else 0
        return "\n".join([l[k:] if l.strip() else "" for l in lignes])

    def indent(text, prefix, predicate=None):
        garde = predicate or (lambda l: l.strip() != "")
        return "\n".join([prefix + l if garde(l) else l for l in text.split("\n")])
