# Comment travailler avec ce livre
## Parcours
Ce manuel s’adresse aux développeurs Python qui découvrent Rust. Commence par les outils et le robot planaire, puis construis un registre de mesures et une extension native EclipseTracker.
## À chaque séance
Lis une leçon, prédis le comportement puis écris ton code. Pour une erreur volontaire, relève le premier diagnostic, la ligne qui introduit la contrainte et celle qui la viole. Reformule la cause avant de modifier le programme. Consulte ensuite le même numéro dans l’autre volume.
## Conventions de compilation
Les expériences sont indépendantes sauf indication contraire. Dans les blocs combinant définitions et instructions, place les instructions dans main. Les définitions de types et de fonctions vont au niveau du module. Les extraits successifs peuvent partager des définitions. Les exemples fautifs se testent séparément. Les deux projets complets sont imprimés en annexes et fournis sous forme de fichiers.
## Périmètre et vérification
Rust stable, édition 2024, CPython 3.12 classique, PyO3 0.27.2. Le livre se lit hors ligne. Prépare les outils et dépendances avant de compiler sans réseau. Sous Linux x86_64, le robot 2R et le noyau Rust ont été testés. Les deux roues ont été construites pour CPython 3.12. Six tests de contrat ont été exécutés sur chacune des deux implémentations d’EclipseTracker. Les fragments sont vérifiés avec le contexte requis. Les commandes shell sont contrôlées syntaxiquement.
