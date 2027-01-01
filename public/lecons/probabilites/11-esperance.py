#! description {Espérance, variance et écart type.}
class Esperance(Scene):
    def construct(self):
        self.next_section(r"Plaçons un poids par poignée. La règle penche vers les grandes valeurs.")
        def x(t):
            return (t-1)*2.35
        def pivot(t):
            a = p(x(t),-1.1)
            return plein([a,a+p(-0.39,-0.66),a+p(0.39,-0.66)],OR)
        M = VGroup(segment(p(-3.3,-1.04),p(3.3,-1.04),IVOIRE,FORT))
        for n,h in enumerate([1,6,3]):
            M.add(nom(str(n),IVOIRE,p(x(n),-1.47),PETIT))
            for j in range(h):
                M.add(barre(p(x(n),-0.94+0.46*j),0.88,0.4,[CIEL,OR,CORAIL][n],0.91))
        S = pivot(0.46)
        self.play(FadeIn(M),FadeIn(S),run_time=1)
        self.play(M.animate.rotate(-0.125,about_point=p(x(0.46),-1.04)),run_time=1.3,rate_func=DOUX)
        self.wait(2.8)

        self.next_section(r"\definition{L’espérance est une moyenne pondérée. $E(X)=\sum_i x_iP(X=x_i)$.}")
        self.play(M.animate.rotate(0.125,about_point=p(x(0.46),-1.04)),S.animate.shift(p(x(1.2)-x(0.46),0)),run_time=2.3,rate_func=DOUX)
        self.wait(3.1)

        self.next_section(r"\application{$E(X)=0\times0{,}1+1\times0{,}6+2\times0{,}3=$ \textbf{$1{,}2$}. C’est le point d’équilibre.}")
        self.play(FadeIn(nom("1{,}2",OR,p(x(1.2),-2.23),42)),run_time=0.9)
        self.wait(5.4)

        self.next_section(r"\attention{Aucune poignée ne contient $1{,}2$ rouge. La moyenne décrit un grand nombre de parties.}")
        self.play(Create(tirets(p(x(1.2),-1.02),p(x(1.2),2.98),OR)),run_time=1.1)
        self.wait(4.2)

        self.next_section(r"\definition{La variance mesure l’écart quadratique moyen. $V(X)=E(X^2)-E(X)^2=1{,}8-1{,}44=0{,}36$.}")
        for i,y in [(0,2.04),(1,2.48),(2,2.92)]:
            self.play(Create(segment(p(x(1.2),y),p(x(i),y),[CIEL,OR,CORAIL][i],TRAIT)),run_time=0.69)
        self.wait(4.1)

        self.next_section(r"\definition{L’écart type vaut $\sigma(X)=\sqrt{V(X)}=0{,}6$. Il mesure la dispersion dans l’unité de $X$.}")
        self.play(Create(segment(p(x(0.6),-2.85),p(x(1.8),-2.85),OR,TRAIT)),run_time=1.2)
        self.play(*[FadeIn(segment(p(x(t),-3.02),p(x(t),-2.68),OR,TRAIT)) for t in [0.6,1.2,1.8]],run_time=0.7)
        self.wait(3.9)
