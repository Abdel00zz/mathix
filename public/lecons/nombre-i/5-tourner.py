#! description {La flèche d'un nombre complexe fait un quart de tour quand on la multiplie par i. Le plan entier tourne avec elle.}
#! point M dans -3.8:3.8 -2.95:2.75 pas 0.95
class Tourner(Scene):
    def construct(self):
        g = grille()
        axes = axes_du_plan()
        un = lettre("1", 52, IVOIRE, C, O[1] - 0.42)
        nom_i = lettre("i", 58, CIEL, 0.28, O[1] + C + 0.02)
        self.add(g, axes, un, nom_i)

        self.next_section("Multiplions $3+i$ par $i$, en développant.")
        z = rayon(O, place(3, 1), OR, 8)
        bout = etoile(place(3, 1), OR, 0.13)
        nom = lettre("3+i", 70, OR, place(3, 1)[0] + (0.1 if HAUT else 0.75), place(3, 1)[1] + 0.5)
        self.add_sound("corde 3")
        self.play(GrowFromPoint(z, O), run_time=0.8)
        self.play(GrowFromCenter(bout), FadeIn(nom), run_time=0.4)
        l1 = MathTex(r"i\,(3+i)", "=", "3i", "+", "i^2", font_size=68, color=IVOIRE).move_to(ou((2.9, -1.5), (0.6, -1.75)))
        l1[4].set_color(CORAIL)
        self.play(Write(l1), run_time=1.1)
        self.wait(0.7)
        l2 = MathTex("=", "-1", "+", "3i", font_size=68, color=CIEL).move_to(ou((2.9, -2.5), (0.6, -2.75))).align_to(l1, RIGHT)
        self.add_sound("cloche 5")
        self.play(TransformFromCopy(l1[4], l2[1]), TransformFromCopy(l1[2], l2[3]), FadeIn(l2[0]), FadeIn(l2[2]), run_time=1.0)
        self.wait(1.3)

        self.next_section("Plaçons ce résultat : la flèche a la même longueur, et l’angle est droit.")
        mobile = VGroup(rayon(O, place(3, 1), CIEL, 8), etoile(place(3, 1), CIEL, 0.13))
        debut = np.arctan2(1, 3)
        arc = Arc(radius=1.3, arc_center=O, start_angle=debut, angle=PI / 2, color=IVOIRE, stroke_width=4)
        self.add_sound("glisse 3 6 2.2")
        self.play(Rotate(mobile, PI / 2, about_point=O), Create(arc), run_time=2.2, rate_func=DOUX)
        nom2 = lettre("-1+3i", 64, CIEL, place(-1, 3)[0] - 1.45, place(-1, 3)[1] - 0.05)
        self.add_sound("cloche 6")
        self.play(FadeIn(nom2), run_time=0.4)
        self.wait(2.2)

        self.next_section(r"\propriete{Multiplier par $i$, c’est faire un quart de tour autour de $0$, dans le sens direct.}")
        self.play(FadeOut(mobile, arc, nom2, nom, z, bout, l1, l2, un, nom_i), run_time=0.6)

        # La fusée reste dans l'image pendant tout le tour.
        def en(a, b):
            return place(0.68 * a - 0.15, 0.94 * b - 0.05)

        corps = Polygon(en(2.0, 0.55), en(4.0, 0.55), en(4.7, 1.1), en(4.0, 1.65), en(2.0, 1.65), color=OR, stroke_width=5, fill_color=OR, fill_opacity=0.35)
        ailes = VGroup(Polygon(en(2.0, 1.65), en(2.9, 1.65), en(1.6, 2.35), color=OR, stroke_width=5, fill_color=OR, fill_opacity=0.6),
                       Polygon(en(2.0, 0.55), en(2.9, 0.55), en(1.6, -0.15), color=OR, stroke_width=5, fill_color=OR, fill_opacity=0.6))
        hublot = Circle(radius=0.23, color=IVOIRE, stroke_width=5, fill_color=CIEL, fill_opacity=0.6).move_to(en(3.45, 1.1))
        feu = Polygon(en(1.95, 1.4), en(1.95, 0.8), en(0.95, 1.1), color=CORAIL, stroke_width=0, fill_opacity=0.95)
        fusee = VGroup(feu, corps, ailes, hublot)
        maille = grille(0.30, 9, 9)
        self.play(FadeIn(fusee, shift=0.6 * RIGHT), FadeIn(maille), run_time=0.7)
        tout = VGroup(maille, fusee)

        def compte(s, couleur):
            return ecrit(s, 88, couleur, ou((4.6, -2.55), (2.2, -3.45)))

        dit = compte(r"\times\, i", CIEL)
        self.add_sound("glisse 1 3 2")
        self.play(Rotate(tout, PI / 2, about_point=O), FadeIn(dit), run_time=2.0, rate_func=DOUX)
        self.add_sound("cloche 3")
        self.wait(2.2)

        self.next_section("Quatre quarts de tour : le plan est revenu à sa place.")
        for k, (s, couleur) in enumerate(((r"\times\, i^2", CORAIL), (r"\times\, i^3", MAUVE), (r"\times\, i^4", OR))):
            suivant = compte(s, couleur)
            self.add_sound(f"glisse {k + 3} {k + 4} 1.3")
            self.play(Rotate(tout, PI / 2, about_point=O), FadeOut(dit, shift=0.3 * UP), FadeIn(suivant, shift=0.3 * UP), run_time=1.3, rate_func=DOUX)
            self.add_sound(f"cloche {k + 4}")
            dit = suivant
            self.wait(0.4)
        self.wait(0.6)

        self.next_section(r"\attention{Multiplier par $-i$ fait tourner dans l’autre sens.}")
        suivant = compte(r"\times\,(-i)", MAUVE)
        self.add_sound("glisse 6 3 1.8")
        self.play(Rotate(tout, -PI / 2, about_point=O), FadeOut(dit, shift=0.3 * DOWN), FadeIn(suivant, shift=0.3 * DOWN), run_time=1.8, rate_func=DOUX)
        self.wait(2.2)
        self.play(FadeOut(tout, suivant), run_time=0.4)

        z2 = VGroup(rayon(O, place(2, 1), OR, 8), etoile(place(2, 1), OR, 0.13))
        nom_z = lettre("z", 74, OR, place(2, 1)[0] + 0.42, place(2, 1)[1] + 0.32)
        M = etoile(place(-3, -2), CIEL, 0.17)
        trait = always_redraw(lambda: rayon(O, M.get_center(), CIEL, 8))
        self.play(FadeIn(z2, nom_z, un, nom_i), FadeIn(trait), FadeIn(M), run_time=0.6)
        self.wait(0.2)
