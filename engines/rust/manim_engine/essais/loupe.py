from manim import *


class Loupe(ZoomedScene):
    """Une courbe vue de près devient une droite."""

    def __init__(self, **kwargs):
        ZoomedScene.__init__(self, zoom_factor=0.3, zoomed_display_width=4, zoomed_display_height=3, image_frame_stroke_width=4, **kwargs)

    def construct(self):
        plan = NumberPlane(x_range=[-6, 6], y_range=[-3.5, 3.5])
        ax = Axes(x_range=[-4, 4], y_range=[-1, 5], x_length=8, y_length=6, tips=False)
        f = ax.plot(lambda x: x**2 / 3, color=BLUE)
        p = Dot(ax.c2p(1.5, 0.75), color=ORANGE)
        self.add(plan, ax, f, p)
        cadre, ecran = self.zoomed_camera.frame, self.zoomed_display
        cadre.move_to(p).set_color(PURPLE)
        ecran.display_frame.set_color(PURPLE)
        ecran.to_corner(UL)
        self.play(Create(cadre))
        self.activate_zooming()
        self.play(self.get_zoomed_display_pop_out_animation())
        self.play(cadre.animate.scale(0.3), run_time=2)
        self.wait(0.5)
        self.play(cadre.animate.scale(2).move_to(ax.c2p(0, 0)))
        self.play(self.get_zoomed_display_pop_out_animation(), rate_func=lambda t: smooth(1 - t))
        self.play(FadeOut(ecran), FadeOut(cadre))
