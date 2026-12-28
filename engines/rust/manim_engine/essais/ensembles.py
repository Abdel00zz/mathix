from manim import *


class OperationsEntreFormes(Scene):
    def construct(self):
        gauche = Ellipse(width=4.0, height=5.0, fill_opacity=0.5, color=BLUE, stroke_width=10).move_to(LEFT)
        droite = gauche.copy().set_color(color=RED).move_to(RIGHT)
        titre = MarkupText("<u>Opérations</u>").next_to(gauche, UP * 3)
        groupe = Group(titre, gauche, droite).move_to(LEFT * 3)
        self.play(FadeIn(groupe))

        i = Intersection(gauche, droite, color=GREEN, fill_opacity=0.5)
        self.play(i.animate.scale(0.25).move_to(RIGHT * 5 + UP * 2.5))
        self.play(FadeIn(Text("Intersection", font_size=23).next_to(i, UP)))

        u = Union(gauche, droite, color=ORANGE, fill_opacity=0.5)
        self.play(u.animate.scale(0.3).next_to(i, DOWN, buff=0.6))
        self.play(FadeIn(Text("Union", font_size=23).next_to(u, UP)))

        e = Exclusion(gauche, droite, color=YELLOW, fill_opacity=0.5)
        self.play(e.animate.scale(0.3).next_to(u, DOWN, buff=0.6))

        d = Difference(gauche, droite, color=PINK, fill_opacity=0.5)
        self.play(d.animate.scale(0.3).next_to(u, LEFT, buff=0.7))

        lettres = Difference(Rectangle(width=3, height=1.2), Text("Mathix", font_size=48), color=TEAL, fill_opacity=1, stroke_width=0).to_corner(DR)
        self.play(Create(lettres))
        formes = [ArrowTriangleTip, ArrowCircleTip, ArrowCircleFilledTip, ArrowSquareTip, ArrowSquareFilledTip, StealthTip]
        fleches = VGroup(*[Arrow(LEFT, RIGHT, tip_shape=f, color=PURPLE) for f in formes]).arrange(DOWN, buff=0.15).to_corner(DL)
        self.play(LaggedStart(*[GrowArrow(f) for f in fleches]))
        self.play(FadeIn(ArcPolygon([0, 0, 0], [1, 0, 0], [0.5, 0.9, 0], color=RED, fill_opacity=0.4).next_to(fleches, RIGHT)))
