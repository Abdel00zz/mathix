#! type animation
#! description {Les carrés de 3 et de moins 3 arrivent au même point. La droite réelle s’ouvre en un plan où deux multiplications par i conduisent de 1 à moins 1.}
from manim import *

config.frame_width = 9
config.frame_height = 16

IVOIRE = "#FFF6E2"
GRIS = "#94AACC"
OR = "#FFCA5C"
CORAIL = "#FF866D"
CIEL = "#75DDFF"


class UniteImaginaire(Scene):
    def construct(self):
        def p(x, y):
            return np.array([x, y, 0])

        def lettre(texte, taille, couleur, x, y):
            return MathTex(texte, font_size=taille, color=couleur).move_to(p(x, y))

        def trait(a, b, couleur, w):
            return Line(a, b, color=couleur, stroke_width=w)

        def etoile(a, c, r=0.09):
            return Dot(a, radius=r, color=c).set_glow(0.27, 0.65)

        def fleche(a, u, v, c):
            return Polygon(a, a-0.18*u+0.078*v, a-0.18*u-0.078*v, color=c, stroke_width=0, fill_opacity=1)

        def arc(x, y, couleur):
            # Même flèche à l’arrivée pour les deux rayons.
            alpha = PI/3.5
            r = (y-x)/(2*np.sin(alpha))
            centre = p((x+y)/2, base+0.14-r*np.cos(alpha))
            return Arc(radius=r, arc_center=centre, start_angle=PI/2+alpha,
                       angle=-2*alpha, color=couleur, stroke_width=3.9)

        base = -1.38
        pas = 0.416
        def axe(x):
            return p(pas*x, base)

        def nombre(x, c):
            return lettre(str(x), 39, c, pas*x, base-0.48)

        def trajet(n):
            return arc(n*pas, 9*pas, IVOIRE)

        def orientation(n):
            h = (9-n)*pas/2*np.tan(PI/7)
            return fleche(p((n+9)*pas/2+0.08, base+0.14+h), RIGHT, UP, IVOIRE)

        self.next_section("Prenez un nombre réel. Élevez-le au carré.")
        depart = lettre(r"x^2 \geq 0", 96, IVOIRE, 0, 4.66)
        support = trait(axe(-10), axe(10), GRIS, 2.4)
        reperes = VGroup()
        cran = TikZ(r"\draw[thick] (0,-0.115) -- (0,0.115);").set_color(GRIS)
        for n in range(-9, 10):
            graduation = cran.copy()
            if n % 3:
                graduation.scale(0.54)
            reperes.add(graduation.move_to(axe(n)))
        zero = nombre(0, GRIS)
        self.add(depart)
        self.wait(0.65)
        self.play(GrowFromCenter(support), run_time=0.83)
        self.play(FadeIn(reperes), FadeIn(zero), run_time=0.52)
        self.wait(0.24)
        self.play(FadeOut(depart, shift=0.2*UP), run_time=0.36)

        # 2,60 s. La flèche et l'écriture arrivent ensemble.
        self.next_section("Trois au carré donne neuf.")
        pos = lettre(r"3^2 =", 97, IVOIRE, -0.04, 4.70)
        neuf = lettre("9", 97, OR, 1.70, 4.56)
        origine = VGroup(etoile(axe(3), IVOIRE), nombre(3, IVOIRE))
        arrivee = VGroup(etoile(axe(9), OR, 0.105), nombre(9, OR))
        petite = trajet(3)
        grande = trajet(-3)
        sens1, sens2 = orientation(3), orientation(-3)
        bille = etoile(axe(3)+0.14*UP, OR, 0.070)
        self.play(Write(pos), FadeIn(origine), run_time=0.65)
        self.play(Create(petite), MoveAlongPath(bille, petite), run_time=0.91)
        self.remove(bille)
        self.play(FadeIn(neuf, shift=0.12*UP), FadeIn(arrivee), FadeIn(sens1), run_time=0.39)
        self.wait(0.45)

        # 5 s. Le signe moins est à l'intérieur des parenthèses.
        self.next_section("Et le carré de moins trois ?")
        neg = lettre(r"(-3)^2 =", 90, IVOIRE, -0.68, 2.84)
        encore = lettre("9", 97, OR, 1.70, 2.72)
        oppose = VGroup(etoile(axe(-3), IVOIRE), nombre(-3, IVOIRE))
        deux = etoile(axe(-3)+0.14*UP, OR, 0.070)
        self.play(Write(neg), FadeIn(oppose), run_time=0.62)
        self.play(Create(grande), MoveAlongPath(deux, grande), run_time=1.04)
        self.remove(deux)
        self.next_section("Neuf aussi !")
        cercle = Circle(radius=0.20, color=OR, stroke_width=3).move_to(axe(9))
        self.play(FadeIn(encore), FadeIn(sens2), GrowFromCenter(cercle), run_time=0.32)
        self.play(cercle.animate.scale(1.9).set_opacity(0), run_time=0.42)
        self.wait(0.30)

        # 7,70 s. Le demi-axe de droite recueille les carrés réels.
        self.next_section("Le carré d’un réel est toujours positif ou nul.")
        possibles = trait(axe(0), axe(10), OR, 5).set_glow(0.16, 0.35)
        self.play(Create(possibles), run_time=0.80)
        self.wait(0.50)
        self.play(FadeOut(petite, grande, sens1, sens2, pos, neg, origine, oppose, neuf, encore), run_time=0.68)
        self.wait(0.32)

        # 10 s. La cible manquante est sur le côté négatif.
        self.next_section("Quel nombre aurait pour carré moins un ?")
        interrogation = lettre("?", 119, IVOIRE, -2.04, 4.02)
        puissance = lettre("2", 65, IVOIRE, -1.46, 4.63)
        egal = lettre("=", 108, IVOIRE, -0.26, 3.94)
        moins = lettre("-1", 108, CORAIL, 1.46, 4.02)
        cible = etoile(axe(-1), CORAIL, 0.10)
        repere = lettre("-1", 41, CORAIL, -pas-0.15, base+0.45)
        self.play(FadeIn(interrogation, shift=0.18*UP), run_time=0.55)
        self.play(Write(puissance), run_time=0.42)
        self.play(Write(egal), run_time=0.47)
        self.play(Write(moins), FadeIn(cible), FadeIn(repere), run_time=0.66)
        pointilles = VGroup()
        def saut(t):
            return p(-2.04+1.48*t*t, 3.17-3.68*t)
        for j in range(16):
            pointilles.add(trait(saut(j/16), saut((j+0.51)/16), CORAIL, 3.4))
        self.play(Create(pointilles), run_time=1.10, rate_func=linear)
        self.wait(0.70)

        self.next_section("Aucun nombre réel.")
        rejet = Circle(radius=0.24, color=CORAIL, stroke_width=3.5).move_to(axe(-1))
        self.play(Create(rejet), run_time=0.40)
        self.wait(0.84)
        self.play(FadeOut(pointilles, rejet), run_time=0.36)

        self.next_section("On introduit un nouveau nombre…")
        # Zoom sur les deux unités. Les deux points se déplacent en même temps.
        centre = axe(0)
        r = 2.53
        un = etoile(axe(1), OR, 0.10)
        nom_un = lettre("1", 46, OR, pas+0.12, base-0.39)
        self.play(FadeOut(reperes, zero, arrivee, possibles), run_time=0.53)
        self.play(FadeIn(un), FadeIn(nom_un), run_time=0.28)
        self.play(un.animate.move_to(centre+r*RIGHT), cible.animate.move_to(centre+r*LEFT),
                  repere.animate.move_to(p(-r-0.40, base+0.42)),
                  nom_un.animate.move_to(p(r+0.38, base-0.39)),
                  run_time=1.28, rate_func=rate_functions.ease_in_out_sine)

        # Le i se révèle sur la dernière syllabe.
        self.next_section("… qu’on appelle i.")
        i = lettre("i", 131, CIEL, -2.01, 4.04)
        self.play(FadeOut(interrogation, shift=0.16*UP), run_time=0.37)
        self.play(FadeIn(i, shift=0.20*UP), run_time=0.64)
        self.wait(0.45)

        # Les deux quarts de tour se construisent sur le même cercle.
        self.next_section("Passons au plan complexe.")
        axe_i = trait(centre+3.22*DOWN, centre+3.24*UP, GRIS, 2.4)
        unite = Circle(radius=r, color="#6E8BAB", stroke_width=2.3).move_to(centre)
        nombres = lettre("0", 34, GRIS, -0.30, base-0.34)
        self.play(GrowFromCenter(axe_i), FadeIn(nombres), run_time=0.53)
        self.play(FadeIn(unite), run_time=0.47)
        angle = ValueTracker(0)
        def rayon():
            t = angle.get_value()
            u = np.cos(t)*RIGHT+np.sin(t)*UP
            v = -np.sin(t)*RIGHT+np.cos(t)*UP
            fin = centre+r*u
            return VGroup(trait(centre, fin-0.13*u, CIEL, 4), fleche(fin, u, v, CIEL),
                          Dot(centre, radius=0.06, color=IVOIRE))
        rayon_mobile = always_redraw(rayon)
        self.add(rayon_mobile)
        self.wait(0.18)

        self.next_section("Multiplier par i, c’est faire un quart de tour.")
        premier = Arc(radius=r, arc_center=centre, start_angle=0, angle=PI/2,
                      color=CIEL, stroke_width=6)
        haut = VGroup(etoile(centre+r*UP, CIEL, 0.108), lettre("i", 53, CIEL, 0.32, base+r+0.33))
        fois = lettre(r"\times i", 45, CIEL, 2.32, base+2.23)
        self.play(Create(premier), angle.animate.set_value(PI/2), FadeIn(fois),
                  run_time=1.65, rate_func=rate_functions.ease_in_out_sine)
        self.play(FadeIn(haut), run_time=0.25)
        self.wait(0.58)

        self.next_section("Deux quarts de tour mènent de 1 à −1.")
        second = Arc(radius=r, arc_center=centre, start_angle=PI/2, angle=PI/2,
                     color=CIEL, stroke_width=6)
        autre = lettre(r"\times i", 45, CIEL, -2.32, base+2.23)
        self.play(Create(second), angle.animate.set_value(PI), FadeIn(autre),
                  run_time=1.20, rate_func=rate_functions.ease_in_out_sine)
        halo = Circle(radius=0.19, color=CORAIL, stroke_width=3).move_to(centre+r*LEFT)
        self.add(halo)
        self.play(halo.animate.scale(1.8).set_opacity(0), run_time=0.35)
        self.wait(0.135)
