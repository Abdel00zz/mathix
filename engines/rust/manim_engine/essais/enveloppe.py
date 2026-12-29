from manim import *


class Enveloppe(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=70 * DEGREES, theta=-50 * DEGREES)
        points = [[1, 1, 1], [-1, 1, -1], [1, -1, -1], [-1, -1, 1], [0, 0, 0.1], [0, 0, 1.6], [1.4, 0, 0]]
        solide = ConvexHull3D(*points, faces_config={"fill_opacity": 0.6})
        self.play(Create(solide))
        self.begin_ambient_camera_rotation(rate=0.3)
        self.wait(1)
