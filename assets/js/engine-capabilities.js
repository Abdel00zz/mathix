// Seul un serveur qui annonce /api/engine peut héberger les sessions de l’interface.
export function hasRemoteEngine(health) {
  return health?.remoteEngine === true;
}
