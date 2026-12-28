#! type animation
#! description {Soixante points partent tous du beau temps. Chaque jour, une part passe à la pluie et une part revient. Les échanges finissent par se compenser.}
from manim import *

config.frame_width = 8
config.frame_height = 5


class Meteo(Scene):
    def construct(self):
        soleil = VGroup(Circle(radius=0.28, color=YELLOW, fill_opacity=1, stroke_width=0),
                        *[Line([0.38 * np.cos(t), 0.38 * np.sin(t), 0], [0.55 * np.cos(t), 0.55 * np.sin(t), 0], color=YELLOW, stroke_width=4) for t in [k * PI / 4 for k in range(8)]]).move_to([-2.1, 1.85, 0])
        nuage = VGroup(*[Circle(radius=r, color=GRAY_B, fill_opacity=1, stroke_width=0).shift([x, y, 0]) for r, x, y in [(0.2, -0.3, 0), (0.29, 0, 0.1), (0.21, 0.31, 0)]],
                       *[Line([x, -0.27, 0], [x - 0.09, -0.52, 0], color=BLUE_B, stroke_width=4) for x in (-0.26, 0.02, 0.3)]).move_to([2.1, 1.85, 0])
        zones = VGroup(*[RoundedRectangle(width=3.5, height=3.3, corner_radius=0.25, color=t, stroke_width=3.5).move_to([x, -0.6, 0]) for x, t in ((-2.1, YELLOW), (2.1, BLUE))])
        self.add(soleil, nuage, zones)

        def place(cote, k):
            """La place numéro k d'une zone : dix par rangée."""
            return np.array([2.1 * cote + 0.31 * (k % 10 - 4.5), 0.68 - 0.44 * (k // 10), 0])

        billes = [Dot(place(-1, k), radius=0.12, color=ORANGE) for k in range(60)]
        beau, pluie = list(range(60)), []

        def jour(sortent, reviennent, duree):
            """Les premiers de chaque file passent de l'autre côté, puis chacun serre les rangs."""
            nonlocal beau, pluie
            a, b = beau[:sortent], pluie[:reviennent]
            beau, pluie = beau[sortent:] + b, pluie[reviennent:] + a
            self.play(*[billes[q].animate(path_arc=-0.7 if q in a else 0.7 if q in b else 0).move_to(place(-1, k)) for k, q in enumerate(beau)],
                      *[billes[q].animate(path_arc=-0.7 if q in a else 0).move_to(place(1, k)) for k, q in enumerate(pluie)], run_time=duree)

        self.next_section("Aujourd’hui, il fait \\textbf{beau} : tous les points sont à gauche.")
        self.play(LaggedStart(*[GrowFromCenter(b) for b in billes], lag_ratio=0.02), run_time=1.4)

        self.next_section("Le lendemain, une part passe à \\textbf{la pluie}.")
        jour(12, 0, 1.8)
        self.wait(0.3)

        self.next_section("Ensuite, les points passent dans \\textbf{les deux sens}.")
        jour(10, 5, 1.7)
        jour(9, 7, 1.5)
        jour(8, 7, 1.3)

        self.next_section("\\bleu{Les échanges finissent-ils par \\textbf{se compenser} ?}")
        for _ in range(4):
            jour(8, 8, 1.1)
        self.wait(0.2)
