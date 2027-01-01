#! description {Les fractions positives remplissent un tableau sans fin. Lire la première ligne ne finit jamais. Un chemin en diagonale les atteint toutes, une par une, en sautant celles que l'on a déjà vues.}
class Fractions(MovingCameraScene):
    def construct(self):
        dx, dy, n = 1.25, 1.12, 8
        o = p(-3.6, 2.3)

        def ici(a, b):
            return (o + p((b - 1) * dx, -(a - 1) * dy)) * TOUT

        def case(a, b, vue=True):
            q = ici(a, b)
            return VGroup(Dot(q, radius=0.44 * TOUT, color=CIEL if vue else "#33457F").couche("point"), MathTex(rf"\dfrac{{{a}}}{{{b}}}", font_size=30 * TOUT, color=NUIT if vue else "#7F8FC4").move_to(q).couche("texte"))
        T = {(a, b): case(a, b) for a in range(1, n) for b in range(1, 13)}
        cadre = self.camera.frame
        self.next_section("Rangeons les fractions positives dans un tableau : une ligne par numérateur, une colonne par dénominateur.")
        cadre.scale(0.62).move_to(ici(1.9, 2.6))
        self.play(FadeIn(VGroup(*[T[(a, b)] for a in range(1, n) for b in range(1, 13)]), lag_ratio=0.01), run_time=1.2)
        self.play(cadre.animate.scale(1 / 0.62).move_to(ORIGIN), run_time=2.6, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("Lire ligne par ligne échoue : la première ligne ne finit jamais.")
        m = Dot(ici(1, 1), radius=0.52 * TOUT, color=CORAIL).set_opacity(0.75)
        self.play(FadeIn(m), run_time=0.3)
        self.add_sound("glisse 2 7 3")
        self.play(m.animate.move_to(ici(1, 12)), cadre.animate.move_to(p(5.2 * TOUT, 0)), run_time=2.6, rate_func=rate_functions.ease_in_sine)
        self.play(FadeOut(m), cadre.animate.move_to(ORIGIN), run_time=1.1, rate_func=DOUX)

        chemin = []
        for s in range(2, 9):
            d = [(a, s - a) for a in range(1, s)]
            chemin += d if s % 2 == 1 else d[::-1]
        t = ValueTracker(0.0)

        def trace():
            u = t.get_value()
            i = int(u)
            P = [ici(*c) for c in chemin[:i + 1]]
            if i + 1 < len(chemin):
                P.append(P[-1] + (u - i) * (ici(*chemin[i + 1]) - P[-1]))
            return VGroup(fil(P + [P[-1] + p(0.001, 0)], OR, 9), Dot(P[-1], radius=0.53 * TOUT, color=CORAIL).set_opacity(0.8))
        self.next_section("Suivons plutôt les diagonales. Chaque fraction est atteinte après un nombre fini de pas.")
        self.play(cadre.animate.scale(0.6).move_to(ici(2.2, 2.7)), run_time=0.9, rate_func=DOUX)
        self.play(FadeIn(always_redraw(trace)), run_time=0.3)
        self.add_sound("glisse 2 6 5")
        self.play(t.animate.set_value(27), cadre.animate.scale(1 / 0.6).move_to(ORIGIN), run_time=5.6, rate_func=DOUX)
        self.wait(0.3)

        self.next_section("Au passage, on saute les répétitions : $\\dfrac{2}{2}$ vaut $\\dfrac{1}{1}$, déjà vue.")
        R = [c for c in T if np.gcd(c[0], c[1]) > 1]
        self.add_sound("goutte 3")
        self.play(*[FadeOut(T[c]) for c in R], *[FadeIn(case(*c, False)) for c in R], run_time=0.9)
        self.wait(3.0)

        self.next_section(r"\definition{Un ensemble est \textbf{dénombrable} quand on peut numéroter ses éléments, un par un.}")
        self.add_sound("cloche 4")
        self.wait(4.0)

        self.next_section(r"\propriete{$\mathbb{N}$, $\mathbb{Z}$ et $\mathbb{Q}$ sont dénombrables : ils ont la \textbf{même taille}.}")
        self.add_sound("accord 4")
        self.wait(4.0)
