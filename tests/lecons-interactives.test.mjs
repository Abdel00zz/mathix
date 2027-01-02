import {test} from 'node:test';
import assert from 'node:assert/strict';
import {tirage} from '../scripts/videos/urne.mjs';
import {lisVideo, pourLaPage} from '../scripts/video-page.mjs';
import {retrouvePosition} from '../scripts/videos/progression.mjs';
import {genre} from '../engines/tikz/src/manim/phrase.js';

test('les trois protocoles donnent les bonnes multiplicités et les bonnes lois', () => {
  for (const mode of ['avec','sans','ensemble']) {
    const rangs = mode === 'avec' ? 5 : 4;
    const couples = new Map(), effectifs = [0,0,0];
    for (let i=0;i<5;i++) for(let j=0;j<rangs;j++) {
      const nombres = [(i+.5)/5, (j+.5)/rangs];
      const [a,b] = tirage(mode,()=>nombres.shift());
      if (mode!=='avec') assert.notEqual(a,b);
      if (mode==='ensemble') assert.ok(a<b);
      const cle = 5*a + b;
      couples.set(cle,1+(couples.get(cle)??0));
      effectifs[Number(a<3)+Number(b<3)]++;
    }
    assert.deepEqual(effectifs, mode==='avec'?[4,12,9]:[2,12,6]);
    assert.ok([...couples.values()].every(n=>n===(mode==='ensemble'?2:1)));
  }
});

for(const [id,nb,pauses,fin] of [['probabilites',12,15,2],['nombres-complexes',13,20,0]]) {
  test(id+' · chaque arrêt précède une suite et conserve son repère audio',async()=>{
    const v=await lisVideo(id), page=pourLaPage(v);
    assert.equal(v.chapitres.length,nb);
    assert.equal(page.chapitres.flatMap(c=>c.reflexions).length,pauses);
    for(const [k,c] of v.chapitres.entries()){
      assert.deepEqual([...c.avis,...c.debout.avis,...c.etendu.avis],[]);
      assert.deepEqual(c.etapes,c.debout.etapes);
      assert.deepEqual(c.etapes,c.etendu.etapes);
      assert.equal(c.questions.length,c.recit?0:fin);
      assert.equal(c.narration.reperes.length,c.etapes.length+c.questions.length);
      let dernier=-1;
      for(const q of c.reflexions){
        assert.ok(q.apres>dernier && q.apres<c.etapes.length-1);
        const temps=c.etapes[q.apres+1].t-.0001;
        const point={chapitre:c.id,mode:'reflexion',temps,duree:c.duree};
        assert.deepEqual(retrouvePosition(v.chapitres,point,()=>-1),{mode:'reflexion',temps,n:k});
        if(q.type==='choix') assert.equal(q.options.filter(x=>x.ok).length,1);
        if(q.type==='ecrire') assert.ok(q.attend && q.sinon);
        dernier=q.apres;
      }
      for(const [i,e] of c.etapes.entries())if(genre(e.texte)[0]==='application'){
        assert.ok(c.reflexions.some(r=>Math.abs(r.apres-i)<=1),c.id);
      }
    }
  });
}
