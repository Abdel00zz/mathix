#! type animation
#! description {Un triangle de Reuleaux de largeur 4 tourne entre les quatre côtés d’un carré. Une loupe montre un contact, le trajet du centre puis un coin inaccessible.}
from manim import *

config.frame_width = 9.6
config.frame_height = 6.4


class ReuleauxCarre(ZoomedScene):
    def __init__(self, **kwargs):
        ZoomedScene.__init__(self, zoom_factor=0.4, zoomed_display_width=3.6,
                            zoomed_display_height=3.6, image_frame_stroke_width=1.6, **kwargs)

    def construct(self):
        cote = 4
        demi = cote / 2
        rayon = cote / np.sqrt(3)
        origine = 2.15 * LEFT
        angle = ValueTracker(0)
        repere = ValueTracker(0)

        def pose(t):
            # Sommets du triangle équilatéral, avant la translation.
            def sommet(i):
                a = PI / 2 + t + i * TAU / 3
                return rayon * np.array([np.cos(a), np.sin(a), 0])

            sommets = [sommet(i) for i in range(3)]

            # Pour chaque axe, un appui est un sommet. L’autre est sur
            # l’arc de cercle centré en ce sommet, à une distance de 4.
            def appui(axe):
                p = sommets[0]
                for q in sommets[1:]:
                    if abs(q[axe]) > abs(p[axe]):
                        p = q
                bord = demi if p[axe] > 0 else -demi
                return p, bord - p[axe]

            horizontal, dx = appui(0)
            vertical, dy = appui(1)
            g = origine + np.array([dx, dy, 0])
            return g, sommets, g[0] + vertical[0], g[1] + horizontal[1]

        def mecanisme():
            g, sommets, x, y = pose(angle.get_value())
            a, b, c = [g + s for s in sommets]
            figure = ArcPolygon(a, b, c, radius=cote, color=TEAL, stroke_width=3.6, fill_opacity=0.14)
            contacts = VGroup()
            for signe in [-1, 1]:
                contacts.add(Dot([origine[0] + signe * demi, y, 0], color=BLUE, radius=0.066))
                contacts.add(Dot([x, signe * demi, 0], color=BLUE, radius=0.066))
            triangle = Polygon(a, b, c, color=TEAL_D, stroke_width=1.5, fill_opacity=0)
            triangle.set_stroke(opacity=0.52 * repere.get_value())
            return VGroup(figure, triangle, contacts, Dot(g, color=ORANGE, radius=0.056))

        carre = Square(side_length=cote, color=WHITE, stroke_width=2.2).move_to(origine)
        mobile = always_redraw(mecanisme)
        cadre = self.zoomed_camera.frame
        def suivre_contact(vue):
            y = pose(angle.get_value())[3]
            vue.move_to(origine + 1.74 * RIGHT + y * UP)

        cadre.set_color(BLUE_B)
        suivre_contact(cadre)
        cadre.add_updater(suivre_contact)
        self.zoomed_display.move_to(2.42 * RIGHT)
        self.zoomed_display.display_frame.set_color(BLUE_B)
        self.next_section("Le carré a pour côté $4$. Les quatre contacts bleus se déplacent. La loupe montre celui de droite.")
        self.add(carre, mobile)
        self.activate_zooming()
        self.wait(0.7)
        self.play(angle.animate.set_value(PI / 3), run_time=5.4)
        self.wait(0.5)

        self.next_section(r"La croix marque le centre du carré. Le centre du triangle équilatéral, en orange, boucle son trajet en $120^\circ$.")
        cadre.clear_updaters()
        croix = VGroup(Line(0.045 * LEFT, 0.045 * RIGHT), Line(0.045 * DOWN, 0.045 * UP))
        croix.move_to(origine).set_stroke(WHITE, width=1.6)
        self.play(cadre.animate.move_to(origine).scale(0.7).set_color(ORANGE),
                  self.zoomed_display.display_frame.animate.set_color(ORANGE),
                  repere.animate.set_value(1), FadeIn(croix), run_time=1.25)
        chemin = VMobject(color=ORANGE, stroke_width=2.5)
        chemin.set_points_smoothly([pose((60 + i) * DEGREES)[0] for i in range(121)])
        self.play(angle.animate.set_value(PI), Create(chemin), rate_func=linear, run_time=8)
        self.wait(0.8)

        self.next_section("Observez le coin supérieur droit. Même au plus près, le sommet laisse un espace entre la forme et le coin.")
        coin = origine + demi * UR
        self.play(cadre.animate.move_to(coin - 0.32 * UR).set_color(BLUE_B),
                  self.zoomed_display.display_frame.animate.set_color(BLUE_B),
                  repere.animate.set_value(0), FadeOut(croix), run_time=1.25)
        self.play(angle.animate.set_value(195 * DEGREES), run_time=2.25)
        g, sommets, x, y = pose(195 * DEGREES)
        ecart = Line(g + sommets[1], coin, color=ORANGE, stroke_width=3)
        self.play(Create(ecart), run_time=0.45)
        self.wait(1.7)

