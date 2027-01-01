#! type animation
#! description {Sur la parabole, une fenêtre de tolérance suit un point. Une même ouverture convient sur le segment de 0 à 2. Sur la droite entière, deux abscisses se rapprochent tandis que leurs carrés restent distants de 1.}
from manim import *

config.frame_width = 16
config.frame_height = 6.75

ENCRE, GRIS, CLAIR = "#172348", "#8793af", "#dfe5f3"
BLEU, VIOLET, ORANGE, ROSE = "#2747f5", "#7444cf", "#e5750a", "#dd2464"


class ContinuiteCarre(Scene):
    def construct(self):
        a = ValueTracker(0.65)
        rayon = ValueTracker(0.45)
        segment = ValueTracker(0)
        zoom = ValueTracker(1)
        suivi = ValueTracker(0)
        # Vue d'ensemble et agrandissement local autour de (a, a²).
        # Dans la loupe, les unités restent fixes même pendant le recul de la caméra.
        def pt(x, y):
            return np.array([x, y, 0])

        def point(p, c, r=0.085):
            return VGroup(Dot(p, color="#ffffff", radius=r+0.027), Dot(p, color=c, radius=r))

        def filet(p, q, c=GRIS, w=2):
            return Line(p, q, color=c, stroke_width=w)

        def zone(p, q, c, force):
            return Rectangle(width=q[0]-p[0], height=q[1]-p[1], stroke_width=0,
                             fill_color=c, fill_opacity=force).move_to((p+q)/2)

        def trace(place, g, d, c, w, n=36):
            return VMobject(stroke_color=c, stroke_width=w).set_points_as_corners(
                [place(g+(d-g)*i/n) for i in range(n+1)])

        def cote(p, q, v, c):
            return VGroup(filet(p, q, c, 3), filet(p-v, p+v, c, 3), filet(q-v, q+v, c, 3))

        def arc_surveille(groupe, courbe, g, d, centre):
            # Les deux seuils exacts sont les intersections avec y = a² ± 1.
            u = np.sqrt(max(0, centre*centre-1))
            v = np.sqrt(centre*centre+1)
            gauche = u if centre > 1 else g
            groupe.add(trace(courbe, max(g, gauche), min(v, d), BLEU, 7))
            if g < gauche:
                groupe.add(trace(courbe, g, gauche, ROSE, 8))
            if d > v:
                groupe.add(trace(courbe, v, d, ROSE, 8))

        # Les éléments fixes de la loupe sont dessinés une fois.
        def local(h, k):
            return pt(3.88+4.55*h, 0.15+1.32*k)

        def fond():
            r = VGroup()
            r.add(filet(pt(0.17, -2.74), pt(0.17, 2.87), CLAIR, 1.6))
            r.add(zone(local(-0.66, -1), local(0.66, 1), VIOLET, 0.09))
            for signe in [-1, 1]:
                r.add(filet(local(-0.66, signe), local(0.66, signe), VIOLET, 2.3))
            r.add(DashedLine(local(-0.66, 0), local(0.66, 0), color=GRIS, stroke_width=1.9, dash_length=0.075))
            r.add(cote(local(0.71, 0), local(0.71, 1), pt(0.065, 0), VIOLET))
            r.add(MathTex(r"\varepsilon", color=VIOLET, font_size=44).move_to(local(0.79, 0.5)))
            return r

        def fenetres():
            x, z, limite = a.get_value(), zoom.get_value(), segment.get_value()
            # Le rayon local reste strictement positif à chaque point.
            d = rayon.get_value()*(1-suivi.get_value()) + suivi.get_value()*0.85/(np.sqrt(x*x+1)+x)
            X, Y = 2.62/z, 0.93/(z*z)
            def place(u, v):
                return pt(-6.12+X*u, -1.36+Y*v)
            def parabole(u):
                return place(u, u*u)
            def agrandi(u):
                return local(u-x, (u-x)*(u+x))
            g, b = -0.54*z*(1-limite), 2.12*z*(1-limite)+2*limite
            r = VGroup()
            # Sur le segment on ne compare que des points qui appartiennent au domaine.
            lo = max(x-d, g)
            hi = min(x+d, b)
            r.add(zone(place(g, x*x-1), place(b, x*x+1), VIOLET, 0.09))
            r.add(zone(place(lo, x*x-1), place(hi, x*x+1), ORANGE, 0.17))
            r.add(filet(pt(-7.59, -1.36), pt(-0.31, -1.36)))
            r.add(filet(pt(-6.12, -1.51), pt(-6.12, 3.04)))
            r.add(MathTex("0", color=ENCRE, font_size=31).move_to(pt(-6.38, -1.66)))
            for i in [1, 2]:
                r.add(filet(place(i, 0)+0.075*DOWN, place(i, 0)+0.075*UP))
                r.add(MathTex(str(i), color=ENCRE, font_size=31).move_to(place(i, 0)+0.31*DOWN))
            r.add(trace(parabole, g, b, "#97a9ee", 4.8, 80))
            # Sur la vue générale, garder la graduation en dehors des contours.
            r.add(filet(place(lo, x*x+1), place(hi, x*x+1), VIOLET, 2.4))
            for u in [lo, hi]:
                r.add(filet(place(u, max(0, x*x-1)), place(u, x*x+1), ORANGE, 2.4))
            if x*x > 1:
                r.add(filet(place(lo, x*x-1), place(hi, x*x-1), VIOLET, 2.4))
            if x > 0.07:
                r.add(DashedLine(place(x, 0), parabole(x), color=GRIS, stroke_width=2, dash_length=0.07))
            r.add(filet(place(lo, 0), place(hi, 0), ORANGE, 7))
            arc_surveille(r, parabole, lo, hi, x)
            r.add(point(parabole(x), ORANGE, 0.094))
            r.add(MathTex("a", color=ORANGE, font_size=44).move_to(pt(place(x, 0)[0], -2.57)))

            # La loupe affiche la parabole complète dans son cadre, avec le même
            # écart horizontal des deux côtés. Les sorties sont colorées en rose.
            r.add(zone(local(-d, -1), local(d, 1), ORANGE, 0.13))
            for s in [-1, 1]:
                r.add(filet(local(s*d, -1), local(s*d, 1), ORANGE, 3.4))
            r.add(cote(local(0, -1.95), local(d, -1.95), pt(0, 0.07), ORANGE))
            r.add(MathTex(r"\delta", color=ORANGE, font_size=43).move_to(local(d/2, -2.25)))
            u = max(x-0.66, g)
            if x*x > 1.85:
                u = max(u, np.sqrt(x*x-1.85))
            v = min(x+0.66, b, np.sqrt(x*x+1.85))
            r.add(trace(agrandi, u, v, "#97a9ee", 4.5))
            arc_surveille(r, agrandi, max(lo, u), min(hi, v), x)
            r.add(point(local(0, 0), ORANGE, 0.108))
            return r

        self.next_section(r"Sur $f(x)=x^2$, suivons le point orange. La loupe de droite garde la même tolérance verticale $\varepsilon=1$.")
        decor = fond()
        vue = always_redraw(fenetres)
        self.add(decor, vue)
        self.play(a.animate.set_value(0.37), run_time=2)
        self.play(a.animate.set_value(0.65), run_time=2)
        self.wait(1.5)

        self.next_section(r"Si $|x-a|<\delta$, on veut $|x^2-a^2|<\varepsilon$. La courbe entre les bords orange doit rester dans la bande violette.")
        self.play(rayon.animate.set_value(0.30), run_time=2.3)
        self.play(rayon.animate.set_value(0.45), run_time=2.3)
        self.wait(1.6)

        self.next_section(r"Gardons le même rayon horizontal $\delta$. La courbe sort en rose avant le bord orange.")
        self.play(a.animate.set_value(1.60), run_time=4.2)
        self.wait(1.8)

        self.next_section(r"Rétrécissons la fenêtre. Tous les points de la courbe entre les bords orange rentrent dans la bande violette.")
        self.play(rayon.animate.set_value(0.25), run_time=3.2)
        self.wait(2.3)

        self.next_section(r"\textbf{Continuité en un point.} Chaque tolérance $\varepsilon>0$ admet un rayon $\delta>0$ qui peut dépendre de $a$.")
        self.play(suivi.animate.set_value(1), run_time=0.5)
        self.play(a.animate.set_value(0.53), run_time=3.3)
        self.play(a.animate.set_value(1.35), run_time=2.6)
        self.wait(0.6)

        self.next_section(r"Limitons-nous à $[0,2]$. Peut-on fixer $\delta$ avant même de choisir le point $a$ ?")
        self.play(segment.animate.set_value(1), suivi.animate.set_value(0), run_time=1.6)
        self.play(a.animate.set_value(0), run_time=3.3)
        self.wait(1.1)

        self.next_section(r"Oui. Pour $\varepsilon=1$, le même rayon $\delta=1/4$ convient partout sur $[0,2]$.")
        self.play(a.animate.set_value(2), run_time=5.5, rate_func=rate_functions.ease_in_out_sine)
        self.wait(0.8)

        self.next_section(r"\textbf{Continuité uniforme.} Sur $[0,2]$, $|x^2-a^2|=|x-a|(x+a)\leq 4|x-a|$. Pour tout $\varepsilon>0$, $\delta=\varepsilon/4$ suffit partout.")
        self.play(a.animate.set_value(0.45), run_time=4)
        self.play(a.animate.set_value(1.72), run_time=2.8)
        self.wait(1.2)

        self.next_section(r"Revenons sur $\mathbb R$. La même ouverture échoue plus loin. Mais un rayon plus petit pourrait-il convenir partout ?")
        self.play(segment.animate.set_value(0), run_time=0.9)
        self.play(a.animate.set_value(3.0), zoom.animate.set_value(1.67), run_time=4.2)
        self.wait(2.1)

        self.next_section(r"Pour le savoir, cherchons deux nombres $a$ et $b$ très proches dont les carrés restent distants de $1$.")
        self.play(FadeOut(decor), FadeOut(vue), run_time=0.8)
        # Deux règles de même échelle. L'écart horizontal des images vaut 1
        # exactement, sans limite numérique ni animation de texte explicatif.
        t = ValueTracker(0.18)
        essai = ValueTracker(0.20)
        montrer = ValueTracker(0)
        def graduations():
            v = VGroup()
            for y in [1.35, -1.35]:
                v.add(filet(pt(-6.1, y), pt(6.1, y), GRIS, 2))
                for i in range(11):
                    x = -4.8+0.96*i
                    v.add(filet(pt(x, y-0.09), pt(x, y+0.09), GRIS, 2))
            return v
        def comparaison():
            x = t.get_value()
            h = 1/(np.sqrt(x*x+1)+x)
            u = -4.8
            v = u + 9.6*h
            r = VGroup()
            d, alpha = essai.get_value(), montrer.get_value()
            test = ROSE if h < d and alpha > 0.5 else VIOLET
            borne = u + 9.6*d
            if alpha > 0:
                r.add(zone(pt(u, 1.14), pt(borne, 1.56), ORANGE, 0.20*alpha))
                r.add(filet(pt(borne, 1.12), pt(borne, 1.58), ORANGE, 3.1).set_stroke(opacity=alpha))
                r.add(MathTex(r"\delta", font_size=39, color=ORANGE).move_to(pt(borne, 0.87)).set_opacity(alpha))
            r.add(filet(pt(u, 1.35), pt(v, 1.35), ORANGE, 8))
            r.add(filet(pt(u, -1.35), pt(4.8, -1.35), test, 8))
            for y, w, gauche, droite, couleur in [(1.35, v, "a", "b", ORANGE), (-1.35, 4.8, "a^2", "b^2", test)]:
                r.add(point(pt(u, y), ENCRE, 0.100))
                r.add(point(pt(w, y), couleur, 0.100))
                r.add(MathTex(gauche, font_size=47, color=ENCRE).move_to(pt(u, y-0.46)))
                r.add(MathTex(droite, font_size=47, color=couleur).move_to(pt(w, y+0.47)))
            r.add(DecimalNumber(h, num_decimal_places=3, font_size=45, color=ORANGE).move_to(pt(0, 2.60)))
            r.add(MathTex("1", font_size=45, color=test).move_to(pt(0, -0.68)))
            return r
        regles = graduations()
        paire = always_redraw(comparaison)
        self.play(FadeIn(regles), FadeIn(paire), run_time=0.8)
        self.wait(3.9)

        self.next_section(r"Prenons $b=\sqrt{a^2+1}$. Les deux règles ont la même échelle. En bas, l’écart vaut toujours $1$.")
        self.play(t.animate.set_value(0.8), run_time=4)
        self.wait(1.6)

        self.next_section(r"Essayons $\delta=0{,}20$. Dès que $b$ entre dans la zone orange, l’écart des carrés devrait être inférieur à $1$.")
        self.play(montrer.animate.set_value(1), run_time=0.8)
        self.wait(0.8)
        self.play(t.animate.set_value(4), run_time=4)
        self.wait(1.5)

        self.next_section(r"Réduisons $\delta$ à $0{,}05$. Plus loin, $b$ entre encore dans la zone et les carrés restent distants de $1$.")
        self.play(essai.animate.set_value(0.05), run_time=1.7)
        self.wait(0.7)
        self.play(t.animate.set_value(14), run_time=3.4)
        self.wait(1.6)

        self.next_section(r"Quand $a$ grandit, l’écart du haut tend vers zéro car $b-a=\dfrac{1}{b+a}$.")
        self.play(t.animate.set_value(16), run_time=2.8)
        self.wait(3)

        self.next_section(r"Pour $\varepsilon=1$, tout $\delta>0$ échoue. On peut avoir $|b-a|<\delta$ et pourtant $|b^2-a^2|=1$.")
        self.play(t.animate.set_value(17), run_time=2.6)
        self.wait(4.2)

        self.next_section(r"Sur $\mathbb R$, la fonction carré est \textbf{continue en chaque point}. Elle n’y est pas uniformément continue.")
        self.wait(5.5)

        self.next_section(r"À $\varepsilon$ fixé, la continuité permet d’adapter $\delta$ à chaque point. La \textbf{continuité uniforme} exige un même $\delta$ partout.")
        self.play(FadeOut(regles), FadeOut(paire), run_time=0.6)
        a.set_value(0.25)
        zoom.set_value(1)
        segment.set_value(1)
        self.play(FadeIn(decor), FadeIn(vue), run_time=0.8)
        self.play(a.animate.set_value(1.69), run_time=4.4)
        self.wait(2)
