from manim import *

LOGO = '<svg viewBox="0 0 100 60"><defs><path d="M0 0h5"/></defs><g transform="translate(10,10)" fill="#294ec1"><path d="M0 40V0l20 20L40 0v40h-8V18L20 30 8 18v22z"/><circle cx="60" cy="20" r="14" fill="none" stroke="#c25a08" stroke-width="4"/><rect x="50" y="36" width="20" height="6" rx="3"/></g></svg>'


class Annexes(Scene):
    """Étiquettes, bord animé, code, nuages, pixels, SVG, échelle logarithmique."""

    def construct(self):
        code = Code(code_string="def f(x):\n    # signe\n    if x > 0:\n        return 1.5\n    return \"non\"", language="python", background="window").scale(0.9).to_corner(UL)
        self.play(Create(code), run_time=1)
        logo = SVGMobject(LOGO, height=1.6).to_corner(UR)
        self.play(DrawBorderThenFill(logo))
        forme = LabeledPolygram([[-1, -1, 0], [2, -1, 0], [2, 0, 0], [0, 0, 0], [0, 1.5, 0], [-1, 1.5, 0]], label=r"\mathcal D", color=TEAL, fill_opacity=0.15, label_config={"font_size": 30}, frame_config={}).shift(0.5 * DOWN)
        self.play(Create(forme))
        bord = AnimatedBoundary(Circle(0.8).shift(4 * RIGHT + DOWN), colors=[RED, BLUE, GREEN], cycle_rate=2)
        self.add(bord)
        self.wait(1.2)
        self.remove(bord)
        nuage = PointCloudDot(density=8, radius=1, color=PURPLE).shift(4 * RIGHT + DOWN)
        nuage.thin_out(2)
        nuage.filter_out(lambda p: p[0] < 3.4)
        self.play(FadeIn(nuage))
        points = PMobject(stroke_width=6, color=ORANGE).add_points([[x / 4, -3, 0] for x in range(-8, 9)])
        image = ImageMobject(np.array([[0, 80, 160, 255], [255, 160, 80, 0]]))
        image.height = 0.8
        image.to_corner(DL)
        self.add(points, image, PGroup(nuage, points))
        arcs = ArcPolygonFromArcs(ArcBetweenPoints(LEFT, RIGHT), ArcBetweenPoints(RIGHT, UP), ArcBetweenPoints(UP, LEFT), color=GOLD).scale(0.5).to_corner(DR)
        etiquette = Label("x^2", box_config={"fill_color": YELLOW, "fill_opacity": 0.4}).move_to(2.6 * UP)
        self.play(Create(arcs), FadeIn(etiquette))
        self.clear()
        ax = Axes(x_range=[0, 6, 1], y_range=[-1, 3, 1], x_length=8, y_length=5, tips=False, axis_config={"include_numbers": True}, y_axis_config={"scaling": LogBase(custom_labels=True)})
        droite = ax.plot(lambda x: 10 ** (x / 2), x_range=[0, 6], color=BLUE)
        self.play(Create(ax), Create(droite))
        self.add(Dot(ax.c2p(2, 10), color=ORANGE))
        self.wait(0.5)
