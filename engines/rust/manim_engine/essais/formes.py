from manim import *


class Formes(Scene):
    def construct(self):
        g = VGroup(
            Circle(), Square(), Triangle(), Star(outer_radius=1), RegularPolygon(6), Ellipse(width=2, height=1), Annulus(inner_radius=0.5, outer_radius=1, fill_opacity=0.6),
            Sector(radius=1, angle=PI / 3), Arc(angle=PI, radius=1), RoundedRectangle(height=1.2, width=2), Polygon([-1, -1, 0], [1, -0.6, 0], [0.2, 1, 0]), Cross(stroke_width=6), DashedVMobject(Circle()), CurvedArrow(LEFT, RIGHT), DoubleArrow(LEFT, RIGHT, buff=0),
            Cutout(Square(), Circle(radius=0.6), fill_opacity=1, color=BLUE), ArcBetweenPoints(LEFT, RIGHT, angle=PI / 2), Vector([1, 1]), LabeledDot("A"), Elbow(width=1),
        )
        for x in g:
            x.scale_to_fit_height(min(1, x.height)) if x.height > 0 else None
        g.arrange_in_grid(4, 5, buff=0.6)
        g.set_color_by_gradient(BLUE, GREEN, ORANGE)
        self.play(LaggedStartMap(DrawBorderThenFill, g, lag_ratio=0.05, run_time=2))
        self.play(g.animate.arrange_in_grid(2, 10, buff=0.2).scale_to_fit_width(12), run_time=1.2)
        self.play(ApplyMethod(g[0].set_fill, RED, 1), Rotate(g[1], PI / 4), SpinInFromNothing(Star(color=GOLD, fill_opacity=1).shift(2.5 * DOWN)))
        self.play(ShrinkToCenter(g[4]), FadeOut(g[5], target_position=ORIGIN), Broadcast(Circle(radius=1), run_time=1.5))
        carre = Square().shift(2.5 * UP + 4 * LEFT)
        self.play(Create(carre))
        self.play(MoveAlongPath(carre, Arc(radius=4, start_angle=PI * 0.75, angle=-PI / 2)), rate_func=linear)
        self.play(CyclicReplace(g[7], g[8], g[9]), Swap(g[10], g[11]), FadeTransform(g[12], g[13].copy()))
        a = Circle(radius=1, fill_opacity=0.5).shift(0.5 * LEFT)
        b = Circle(radius=1, fill_opacity=0.5).shift(0.5 * RIGHT)
        self.clear()
        self.play(AnimationGroup(FadeIn(a), FadeIn(b), lag_ratio=0.3))
        self.play(Homotopy(lambda x, y, z, t: (x, y + 0.5 * np.sin(PI * t) * np.sin(2 * x), z), VGroup(a, b)))
