#! description {Des points en spirale tournent autour du nombre i.}
class Final(Scene):
    def construct(self):
        self.next_section("Né d’une équation sans solution, $i$ fait tourner tout un plan.")

        def teinte(x):
            # Du bleu à l'or en passant par l'ivoire.
            return interpolate_color(ManimColor(CIEL), ManimColor(IVOIRE), 2 * x) if x < 0.5 else interpolate_color(ManimColor(IVOIRE), ManimColor(OR), 2 * x - 1)

        q = VGroup()
        for k in range(150):
            r = 1.05 + 0.019 * k
            t = k * 2.399963
            q.add(Dot(p(r * np.cos(t), r * np.sin(t)), radius=0.032 + 0.0006 * k, color=teinte(k / 149)))
        grand = lettre("i", 300, IVOIRE, 0, 0.1)
        self.add_sound("souffle 2.4")
        self.play(LaggedStart(*[GrowFromCenter(d) for d in q], lag_ratio=0.02), FadeIn(grand, scale=0.6), run_time=2.2)
        self.add_sound("glisse 1 6 3.4")
        self.play(Rotate(q, PI / 2, about_point=p(0, 0)), FadeOut(grand), run_time=3.4, rate_func=DOUX)
        self.add_sound("accord 6")
        self.wait(1.4)
