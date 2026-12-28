from manim import *
import random


class Pastille(VGroup):
    """Un objet personnel, avec héritage et propriétés."""

    def __init__(self, texte, couleur=BLUE, **reglages):
        super().__init__(**reglages)
        self.disque = Circle(radius=0.35, color=couleur, fill_opacity=0.8)
        self.nom = Text(texte, font_size=28)
        self.nom.move_to(self.disque)
        self.add(self.disque, self.nom)

    def allume(self):
        self.disque.set_fill(YELLOW)
        return self


class Allures(Scene):
    def construct(self):
        random.seed(3)
        noms = [linear, smooth, rush_into, rush_from, there_and_back, wiggle, double_smooth, lingering, exponential_decay, rate_functions.ease_out_bounce, rate_functions.ease_in_out_elastic]
        lignes = VGroup(*[Line(5 * LEFT, 5 * RIGHT, color=GRAY).set_opacity(0.4) for _ in noms]).arrange(DOWN, buff=0.55)
        points = VGroup(*[Dot(l.get_start(), color=c) for l, c in zip(lignes, color_gradient([BLUE, ORANGE], len(noms)))])
        self.add(lignes, points)
        self.play(*[p.animate(rate_func=f).move_to(l.get_end()) for p, l, f in zip(points, lignes, noms)], run_time=2)
        self.play(Succession(*[FadeOut(p, run_time=0.1) for p in points]))
        self.play(FadeOut(lignes))
        l = [Pastille(str(i), couleur=random.choice([RED, GREEN, BLUE])) for i in range(6)]
        rang = VGroup(*l).arrange(RIGHT, buff=0.4)
        self.play(LaggedStart(*(FadeIn(x, shift=UP) for x in l), lag_ratio=0.2))
        valeurs = [5, 2, 4, 1, 3, 0]
        # Tri à bulles, avec des échanges animés.
        for i in range(len(valeurs)):
            for j in range(len(valeurs) - 1 - i):
                if valeurs[j] > valeurs[j + 1]:
                    valeurs[j], valeurs[j + 1] = valeurs[j + 1], valeurs[j]
                    self.play(Swap(l[j], l[j + 1]), run_time=0.15)
                    l[j], l[j + 1] = l[j + 1], l[j]
        self.play(*[x.animate.allume() for x in l[:2]])
        info = {x: f"{x:.2f}" for x in (1 / 3, 2 / 3)}
        t = Text(", ".join(info.values()) + f" et {sum(valeurs):>4}").to_edge(DOWN)
        self.play(Write(t))
