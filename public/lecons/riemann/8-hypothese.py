#! description {Des zéros rouges alignés sur la droite violette. L'un d'eux s'écarte avec son reflet : son onde grossit et couvre les autres. Ils reviennent, et l'escalier doré retrouve sa courbe.}
class Hypothese(Scene):
    def construct(self):
        if HAUT:
            G, dl, W0, W1, M = p(-2.9, -2.9), 0.75, -1.6, 3.6, 0.0
        else:
            G, dl, W0, W1, M = p(-4.6, -2.95), 1.1, -2.3, 5.6, 0.1
        haut = 6.05
        e, s, dx = ValueTracker(haut / 52), ValueTracker(0.0), ValueTracker(0.0)     # échelle des hauteurs ; écart du zéro qui s'échappe ; place de la bande
        FUGUE = 4

        def ici(a, t):
            return G + p(dx.get_value() + (a - 0.5) * 2 * dl, e.get_value() * t)

        def points():
            V = VGroup()
            for i, t in enumerate(ZEROS[:60]):
                if e.get_value() * t > haut - 0.1:
                    break
                d = s.get_value() if i == FUGUE else 0.0
                r = interpolate(0.05, 0.1, min(1.0, max(0.0, (e.get_value() - 0.04) / 0.07)))
                V.add(point(ici(0.5 + d, t), CORAIL, r))
                if d > 0.001:
                    V.add(point(ici(0.5 - d, t), CORAIL, r))
            return V
        bande = plein([ici(0, 0), ici(0, 0) + p(0, haut), ici(1, 0) + p(0, haut), ici(1, 0)], GRIS, 0.14)
        ligne = segment(ici(0.5, 0), ici(0.5, 0) + p(0, haut), VIOLET, FORT)
        Z = always_redraw(points)

        self.next_section(r"\definition{\textbf{Hypothèse de Riemann} : tous les zéros de la bande critique sont sur la droite critique.}")
        self.add_sound("grave")
        self.play(FadeIn(bande), run_time=0.4)
        self.play(Create(ligne), run_time=1.0)
        self.add_sound("accord 4")
        self.play(FadeIn(Z), run_time=0.7)
        self.wait(3.6)

        # À droite, les ondes, comparées à la racine de x : toutes gardent la même taille, sauf celle qui s'échappe.
        U = np.linspace(0, 1, 300)

        def onde(i):
            g, d = ZEROS[i], s.get_value() if i == FUGUE else 0.0
            return fil([p(W0 + (W1 - W0) * u, M + 0.3 * np.exp(7.5 * d * u) * np.sin(g * 1.05 * u)) for u in U], CORAIL if i == FUGUE else OR, TRAIT if i == FUGUE else CONSTRUIT, 1.0 if i == FUGUE else 0.4)
        autres = VGroup(*[onde(i) for i in (0, 1, 2, 3)])
        folle = always_redraw(lambda: onde(FUGUE))
        self.next_section("Et si un seul zéro s’écartait ? Il aurait un reflet, de l’autre côté de la droite.")
        self.play(FadeIn(autres), FadeIn(folle), run_time=0.6)
        self.add_sound("glisse 4 7 3")
        self.play(s.animate.set_value(0.28), run_time=2.6, rate_func=DOUX)
        self.wait(1.8)

        self.next_section("Son onde grossirait plus vite que toutes les autres. L’escalier serait bien plus irrégulier.")
        self.add_sound("grave")
        self.wait(4.0)

        self.next_section(r"\propriete{Si tous restent sur la droite, aucune onde ne domine : l’escalier suit sa courbe au plus près.}")
        self.add_sound("glisse 7 4 2")
        self.play(s.animate.set_value(0.0), run_time=2.0, rate_func=DOUX)
        self.add_sound("accord 5")
        self.wait(3.2)

        self.next_section(r"\attention{Dix mille milliards de zéros vérifiés ne font \textbf{pas} une preuve : il en reste une infinité.}")
        self.play(FadeOut(autres), FadeOut(folle), run_time=0.4)
        self.add_sound("glisse 2 9 4")
        self.play(e.animate.set_value(haut / 160), run_time=3.0, rate_func=DOUX)
        self.wait(2.2)

        self.next_section("En novembre 2026, une preuve a été publiée, puis vérifiée par ordinateur. Des mathématiciens la relisent encore.")
        self.add_sound("corde 4")
        self.play(dx.animate.set_value(-G[0]), bande.animate.shift(p(-G[0], 0)), ligne.animate.shift(p(-G[0], 0)), run_time=1.2, rate_func=DOUX)
        self.play(ligne.animate.set_stroke(width=FORT + 4), run_time=0.8)
        self.play(ligne.animate.set_stroke(width=FORT), run_time=0.8)
        self.wait(2.4)

        # Le même escalier et sa courbe : la vue recule de 32 à 1 000.
        LL, H = (6.4, 6.0) if HAUT else (10.4, 5.4)
        O = p(-LL / 2 + 0.1, -H / 2 + 0.15)
        P, X = premiers(1000), ValueTracker(32.0)
        C = []
        for i in range(260):
            x = 1.05 * (1000 / 1.05) ** (i / 259)
            t, r, lx = 1.0, 1.0, np.log(x)
            for k in range(1, 40):
                t *= lx / k
                r += t / (k * zeta(complex(k + 1, 0)).real)
            C.append((x, r - 1 / lx + np.arctan(PI / lx) / PI))

        def q(x, y):
            return O + p(x / X.get_value() * LL, y / (12.2 * (X.get_value() / 32.0) ** 0.775) * H)
        bleue = always_redraw(lambda: fil([q(x, y) for x, y in C if y > 0 and x <= X.get_value() * 1.001], CIEL, FORT + 2, 0.6))
        doree = always_redraw(lambda: fil([q(x, y) for x, y in escalier(P, X.get_value())], OR, TRAIT))
        self.next_section("De près, aucun rythme. De loin, un ordre parfait. Les zéros de zêta relient les deux.")
        self.play(*[FadeOut(x) for x in self.mobjects], run_time=0.5)
        self.play(FadeIn(axes(O, LL + 0.5, H + 0.35)), FadeIn(bleue), FadeIn(doree), run_time=0.6)
        self.wait(1.2)
        self.add_sound("glisse 2 8 4")
        self.play(X.animate.set_value(1000.0), run_time=4.0, rate_func=rate_functions.ease_in_out_cubic)
        self.add_sound("accord 6")
        self.wait(2.4)
