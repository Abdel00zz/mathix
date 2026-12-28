#! type animation
#! description {L’eau d’un bassin, agitée par une vague, se calme peu à peu ; son niveau devient horizontal à la hauteur moyenne.}
from manim import *

config.frame_width = 8
config.frame_height = 5.6


class Moyenne(Scene):
    def construct(self):
        a, b = 0.8, 6.0
        vague = lambda x: 2.2 + 0.95 * np.sin(1.25 * x - 0.7) + 0.32 * np.sin(2.6 * x)
        V = lambda x: 2.2 * x - 0.76 * np.cos(1.25 * x - 0.7) - 0.32 / 2.6 * np.cos(2.6 * x)
        moyen = (V(b) - V(a)) / (b - a)

        def cherche(h, g, d):
            """Abscisse où h s’annule, entre g et d."""
            for _ in range(40):
                m = (g + d) / 2
                if h(m) * h(g) <= 0:
                    d = m
                else:
                    g = m
            return g

        ax = Axes(x_range=[0, 6.9], y_range=[0, 4], x_length=7, y_length=4.5, tips=True,
                  axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).shift(0.15 * UP + 0.12 * RIGHT)
        grille = VGroup(*[Line(ax.c2p(i, 0), ax.c2p(i, 3.7)) for i in range(1, 7)],
                        *[Line(ax.c2p(0, j), ax.c2p(6.6, j)) for j in range(1, 4)]).set_stroke(BLUE_E, 1.5, 0.55)
        base = ax.c2p(0, 0)[1] - 0.46  # les lettres reposent sur la même ligne

        def lettre(n, x, teinte=WHITE):
            m = MathTex(n, font_size=42, color=teinte)
            return m.move_to([ax.c2p(x, 0)[0], base + m.height / 2, 0])

        noms = VGroup(lettre("a", a), lettre("b", b))
        murs = VGroup(*[Line(ax.c2p(x, 0), ax.c2p(x, 3.75), color=GRAY_A, stroke_width=6) for x in (a, b)])

        # `h` : ce qui reste de la vague, 1 au départ, 0 quand l'eau est calme.
        h = ValueTracker(1)
        niveau = lambda x: moyen + h.get_value() * (vague(x) - moyen)
        surface = always_redraw(lambda: ax.plot(niveau, x_range=[a, b], color=BLUE_B, stroke_width=6).set_glow(0.18, 0.45))
        eau = always_redraw(lambda: ax.get_area(surface, x_range=[a, b], color=[BLUE_E, BLUE], opacity=[0.35, 0.85], sheen_direction=UP))
        self.add(grille, eau, ax, murs, surface, noms)

        self.next_section("L’eau d’un bassin, figée en pleine vague.")
        self.wait(1.4)

        self.next_section("On la laisse se calmer : \\textbf{rien n’entre, rien ne sort}.")
        self.play(UpdateFromAlphaFunc(h, lambda m, t: m.set_value((1 - t) ** 1.7 * np.cos(6 * PI * t))), run_time=5.5, rate_func=linear)
        ligne = DashedLine(ax.c2p(-0.05, moyen), ax.c2p(6.6, moyen), color=YELLOW, stroke_width=5)
        mu = MathTex(r"\mu", font_size=46, color=YELLOW).next_to(ax.c2p(0, moyen), LEFT, buff=0.12)
        self.play(Create(ligne), FadeIn(mu), run_time=0.9)
        self.wait(0.3)

        self.next_section("Les bosses remplissent \\textbf{exactement} les creux.")
        self.play(h.animate.set_value(1), run_time=1.4)
        c = cherche(lambda x: vague(x) - moyen, 2.5, 4.4)
        d = cherche(lambda x: vague(x) - moyen, 4.4, b)
        E = lambda g, x: V(x) - V(g) - moyen * (x - g)  # ce qui dépasse du niveau, de g à x
        coupe = cherche(lambda x: E(c, x) + E(a, c), c + 0.01, d)  # le creux se partage entre les deux bosses
        plat, crete = ax.plot(lambda x: moyen, x_range=[a, b]), ax.plot(vague, x_range=[a, b])
        partie = lambda g, x, teinte: ax.get_area(crete, x_range=[g, x], bounded_graph=plat, color=teinte, opacity=0.85)
        bosses = VGroup(partie(a, c, ORANGE), partie(d, b, YELLOW))
        creux = VGroup(partie(c, coupe, ORANGE), partie(coupe, d, YELLOW))
        self.play(FadeIn(bosses), run_time=0.7)
        self.wait(0.3)
        partis = bosses.copy()
        self.add(partis)
        self.play(bosses.animate.set_opacity(0.18), Transform(partis[0], creux[0], path_arc=-0.7), run_time=1.5)
        self.play(Transform(partis[1], creux[1], path_arc=0.7), run_time=1.1)
        self.wait(0.6)

        self.next_section("\\bleu{La vague passe \\textbf{forcément} par ce niveau : ici, en $c$.}")
        pied = DashedLine(ax.c2p(c, moyen), ax.c2p(c, 0), color=WHITE, stroke_width=4)
        self.play(FadeOut(bosses, partis), FadeIn(GlowDot(ax.c2p(c, moyen), radius=0.36), scale=0.3), run_time=0.8)
        self.play(Create(pied), FadeIn(lettre("c", c, YELLOW)), run_time=0.8)
        self.play(FadeIn(GlowDot(ax.c2p(d, moyen), radius=0.24, color=BLUE_B), scale=0.3), run_time=0.5)
        self.wait(0.8)
