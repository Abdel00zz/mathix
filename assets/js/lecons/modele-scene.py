#! description {Un carré se dessine, puis devient un cercle.}
class Chapitre(Scene):
    def construct(self):
        k = TOUT
        self.next_section("Commençons par une phrase courte.")
        carre = Square(side_length=3 * k, color=CIEL, fill_opacity=0.25)
        self.add_sound("goutte 3")
        self.play(Create(carre), run_time=1.5)
        self.wait(2)

        self.next_section(r"\definition{Un \textbf{mot important} se met en rouge.}")
        self.add_sound("cloche 3")
        self.play(Transform(carre, Circle(radius=1.5 * k, color=OR, fill_opacity=0.25)), run_time=1.5, rate_func=DOUX)
        self.wait(3)
