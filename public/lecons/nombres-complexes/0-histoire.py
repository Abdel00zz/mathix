#! description {De Cardan à Bombelli, puis de la parabole réelle à deux solutions sur l’axe imaginaire.}
class Histoire(Scene):
    def construct(self):
        def courbe(f,a,b,c):
            return VMobject(stroke_color=c,stroke_width=TRAIT).set_points_as_corners([f(t) for t in np.linspace(a,b,161)])

        self.next_section("En Italie, au XVIe siècle, Cardan étudie des équations du troisième degré, comme $x^3=15x+4$.")
        def cube(t):
            return p(t*0.72, (t**3-15*t-4)*0.094)
        axe = fleche(p(-3.56,0),p(3.56,0),GRIS,CONSTRUIT,0.16)
        self.play(Create(axe),run_time=0.6)
        self.play(Create(courbe(cube,-4.45,4.6,CIEL)),run_time=2.05)
        self.wait(1.6)

        self.next_section(r"Son calcul fait apparaître $\sqrt{-121}$. Pourtant, $4$ convient bien, puisque $4^3=64=15\times4+4$.")
        self.play(FadeIn(point(cube(4),OR)),FadeIn(nom("4",OR,p(3.11,-0.38),40)),run_time=0.8)
        self.wait(3.5)

        self.next_section("En 1572, Bombelli publie des règles pour calculer avec ces quantités étonnantes.")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.5)
        self.play(Create(segment(p(-3,0),p(3,0),GRIS,CONSTRUIT)),run_time=0.8)
        for i,d in enumerate(["1545","1572"]):
            x = -1.85+3.7*i
            self.play(FadeIn(point(p(x,0),OR)),FadeIn(nom(d,IVOIRE,p(x,-0.55),43)),FadeIn(nom([r"\mathrm{Cardan}",r"\mathrm{Bombelli}"][i],CIEL,p(x,0.56),45)),run_time=0.65)
        self.wait(1.6)

        self.next_section(r"Essayons une équation plus simple. Pour résoudre $x^2+1=0$ dans $\mathbb R$, que faudrait-il obtenir pour $x^2$ ?")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.5)
        O = p(0,-2.04)
        axes = VGroup(fleche(O-3.42*RIGHT,O+3.42*RIGHT,GRIS,CONSTRUIT,0.19),fleche(O-0.55*UP,O+5.12*UP,GRIS,CONSTRUIT,0.19),nom("0",GRIS,O+p(-0.29,-0.31)),nom("x",GRIS,O+p(3.32,-0.32)))
        self.play(FadeIn(axes),run_time=0.9)
        self.wait(2.6)

        self.next_section(r"Pour tout réel $x$, $x^2\geq 0$. Ajoutons $1$. Jusqu’où la courbe de $y=x^2+1$ descend-elle ?")
        U = 1.35
        arc = courbe(lambda t: O+p(t,t*t)*U,-1.55,1.55,CIEL)
        self.play(Create(arc),run_time=1.6)
        self.play(arc.animate.shift(U*UP),run_time=1.55,rate_func=DOUX)
        self.wait(1.35)

        self.next_section(r"\propriete{Le minimum vaut $1$, atteint pour $x=0$. La courbe ne coupe jamais l’axe horizontal. Aucune solution réelle.}")
        self.play(FadeIn(point(O+U*UP,OR)),Create(segment(O,O+U*UP,OR,TRAIT)),FadeIn(nom("1",OR,O+p(-0.34,U-0.16))),run_time=1.1)
        self.wait(3.2)

        self.next_section(r"\definition{On étend les réels aux complexes. On y choisit un nombre $i$ tel que $i^2=-1$.}")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.6)
        self.play(Create(fleche(p(-3.29,0),p(3.29,0),GRIS,CONSTRUIT)),FadeIn(nom(r"\mathbb R",GRIS,p(3.17,-0.4))),run_time=0.7)
        self.play(Create(fleche(p(0,-2.75),p(0,2.75),GRIS,CONSTRUIT)),FadeIn(nom("0",GRIS,p(-0.28,-0.32))),run_time=0.9)
        self.play(FadeIn(point(p(0,1.82),OR)),FadeIn(nom("i",OR,p(0.46,1.82),46)),run_time=0.7)
        self.wait(1.7)

        self.next_section(r"\application{On vérifie $i^2+1=-1+1=0$. Que donne son opposé $-i$ ?}")
        self.play(FadeIn(nom("?",MAUVE,p(0.5,-1.82),46)),run_time=0.75)
        self.wait(3.5)

        self.next_section(r"\propriete{Comme $x^2+1=(x-i)(x+i)$, les seules solutions dans $\mathbb C$ sont $i$ et $-i$.}")
        self.play(FadeOut(self.mobjects[-1]),run_time=0.35)
        self.play(FadeIn(point(p(0,-1.82),CORAIL)),FadeIn(nom("-i",CORAIL,p(0.55,-1.82),46)),run_time=0.9)
        self.wait(3.15)
