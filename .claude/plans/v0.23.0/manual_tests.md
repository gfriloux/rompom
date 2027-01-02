# Tests manuels — v0.23.0

Ce que les tests automatiques ne couvrent pas. À exécuter par le mainteneur, sur un terminal.

1. **Un vrai répertoire de travail.** Dans un répertoire portant un `state.yml` écrit par v0.22, lancer `rompom --plain <système>`. Attendu : aucun avertissement « is unreadable », les ROM inchangées sortent `unchanged`, aucun `pkgver` bumpé.
2. **Reprise.** Interrompre un run par Ctrl-C avec v0.22, relancer avec v0.23 et répondre oui. Attendu : la reprise est proposée et se déroule.
3. **`--update-config`** sur une copie d'une configuration à l'ancien format `ia_items`. Attendu : les clés gardent leur ordre, `source.internet_archive` apparaît, le fichier se recharge.
4. **Une faute dans la configuration.** Casser une ligne du bloc `screenscraper` d'une copie. Attendu : le message donne la ligne, et ne cite aucune ligne du fichier.
