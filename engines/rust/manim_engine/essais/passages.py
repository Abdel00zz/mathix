from manim import *


class Passages(Scene):
    """Frappe au curseur, vitesse qui change, passage d'une animation à l'autre."""

    def construct(self):
        texte = Text("Bonjour", font_size=48).to_edge(UP)
        curseur = Rectangle(color=GRAY_A, fill_color=GRAY_A, fill_opacity=1, height=0.7, width=0.08).move_to(texte[0])
        self.play(TypeWithCursor(texte, curseur))
        self.play(Blink(curseur, blinks=2))
        self.play(UntypeWithCursor(texte, curseur))
        p = Dot(4 * LEFT, color=BLUE)
        self.play(ChangeSpeed(p.animate(run_time=1, rate_func=linear).shift(8 * RIGHT), speedinfo={0.3: 1, 0.4: 0.1, 0.6: 0.1, 1: 1}))
        a, b = Square(color=RED).shift(2 * LEFT), Circle(color=GREEN, fill_opacity=0.5).shift(2 * RIGHT)
        self.play(TransformAnimations(Create(a, run_time=2), FadeIn(b, run_time=2)))
        self.play(SmoothedVectorizedHomotopy(lambda x, y, z, t: (x + 0.3 * t * np.sin(3 * y), y, z), a), run_time=1)
        self.wait(0.3)
