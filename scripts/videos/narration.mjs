// Un seul enregistrement décodé à la fois. Chaque phrase et chaque question
// ont leur propre intervalle dans la piste du chapitre, en secondes.
// Une phrase sans prise a null pour intervalle : elle se lit, sans voix.
export function ouvreNarration(son, surChange) {
  let cache, actif, reprise, fin, disponible = !!(globalThis.AudioContext || globalThis.webkitAudioContext);
  function charge(piste, contexte) {
    if (cache?.piste !== piste) {
      const tampon = fetch(piste.src).then(r => r.arrayBuffer()).then(b => contexte.decodeAudioData(b));
      cache = { piste, tampon };
    }
    return cache.tampon;
  }

  function termine(lecture) {
    if (lecture !== actif) return;
    // Une pause dans le silence qui suit une phrase ne doit pas la faire répéter.
    const { piste, numero } = lecture;
    reprise = { piste, numero, lu: piste.reperes[numero][1] };
    actif = null;
    voix.surParole?.(false);
    const suite = fin;
    fin = null;
    suite?.();
  }

  function position() {
    const lecture = actif ?? reprise;
    if (!lecture) return;
    const { piste, numero, lu, depart } = lecture;
    const ecoule = depart === undefined ? 0 : son.contexte.currentTime - depart;
    return { numero, lu: Math.min(piste.reperes[numero][1], lu + Math.max(0, ecoule)) };
  }

  const voix = {
    get existe() { return disponible; },
    get parle() { return !!actif; },
    position,
    restaure(piste, numero, marque) {
      voix.tais();
      if (marque?.numero !== numero || !Number.isFinite(marque.lu)) return;
      const intervalle = piste.reperes[numero];
      if (intervalle && marque.lu >= 0 && marque.lu <= intervalle[1]) {
        reprise = { piste, numero, lu: marque.lu };
      }
    },
    async dit(piste, numero) {
      const lu = reprise?.piste === piste && reprise.numero === numero ? reprise.lu : 0;
      voix.tais();
      const c = son.contexte;
      if (!disponible || !c || !piste.reperes[numero]) return;
      const [debut, duree] = piste.reperes[numero];
      if (lu >= duree) { reprise = { piste, numero, lu: duree }; return; }
      const lecture = actif = { piste, numero, lu };
      voix.surParole?.(true);
      try {
        const buffer = await charge(piste, c);
        if (actif !== lecture) return;
        const source = c.createBufferSource();
        source.buffer = buffer;
        // Un volume à elle : une pause éteint la voix en quelques millisecondes, sans claquement.
        const volume = c.createGain();
        source.connect(volume).connect(son.sortieVoix);
        lecture.volume = volume;
        lecture.source = source;
        lecture.depart = c.currentTime;
        source.onended = () => termine(lecture);
        source.start(0, debut + lu, duree - lu);
      } catch {
        if (actif !== lecture) return;
        // Le texte du calcul reste visible même si l'appareil ne décode pas la piste.
        disponible = false;
        surChange();
        termine(lecture);
      }
    },
    tais(pause = false) {
      const lecture = actif;
      // Ne pas garder de référence au nœud audio une fois celui-ci arrêté.
      if (!pause) reprise = null;
      else if (lecture) reprise = { piste: lecture.piste, ...position() };
      actif = null;
      fin = null;
      if (!lecture) return;
      if (lecture.source) {
        const { source, volume } = lecture, t = son.contexte?.currentTime ?? 0;
        source.onended = () => volume.disconnect();
        volume.gain.setTargetAtTime(0, t, 0.012);
        source.stop(t + 0.07);
      }
      voix.surParole?.(false);
    },
    apres(f) { if (actif) fin = f; else f(); },
  };
  return voix;
}

