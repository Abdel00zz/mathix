from manim import *


class Lineaire(LinearTransformationScene):
    """Une matrice déplace la grille ; l'aire du carré unité est multipliée par le déterminant."""

    def __init__(self):
        super().__init__(show_coordinates=True, leave_ghost_vectors=True)

    def construct(self):
        self.add_unit_square()
        v = self.add_vector([1, 2], color=YELLOW)
        self.add_transformable_label(v, "v", "A")
        self.add_title("Le plan se transforme")
        self.apply_matrix([[2, 1], [0, 1]], run_time=1.5)
        self.wait(0.5)
        self.apply_inverse([[2, 1], [0, 1]], run_time=1)
        self.apply_nonlinear_transformation(lambda p: p + 0.3 * np.array([np.sin(p[1]), np.sin(p[0]), 0]), run_time=1)
