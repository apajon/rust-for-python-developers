# EclipseTracker • Proposition de référence

OrbitLab suit les observations simulées d’un satellite. True indique une éclipse. on_sample reçoit chaque observation, on_transition les changements, on_ingress les entrées dans l’ombre et on_egress les sorties. observe enregistre une observation et in_shadow renvoie le dernier état.

Python 3.12 classique, Rust stable édition 2024, uv. Depuis ce dossier sous macOS ou Linux, avec accès aux dépendances lors de la première installation.

~~~sh
uv venv --python 3.12 .venv
source .venv/bin/activate
uv pip install "maturin==1.17.1"
REFERENCE_ONLY=1 python -m unittest discover -s tests
cargo test --manifest-path core/Cargo.toml
(cd native && maturin develop --release)
python -m unittest discover -s tests
python demo.py
python replay.py
python replay.py --native
python replay.py --native --fail
python bench.py
(cd native && maturin build --release -i python)
uv venv --python 3.12 .wheel
uv pip install --python .wheel/bin/python native/target/wheels/*.whl
.wheel/bin/python -m unittest discover -s tests
~~~

Une seule wheel compatible dans le dossier. Le test complet exige le module natif. Le mode REFERENCE_ONLY ne valide que Python. Voir les corrigés 9.1 et 9.2 pour les choix.

Chaque appel accepté à observe actualise la date système en ns depuis l’époque Unix. La date initiale 0 est conventionnelle. La version compte les changements. L’ordre est update, puis change et front si la valeur diffère. État validé avant rappel. Une exception interrompt la livraison. Les inscriptions et clear prennent effet au cycle suivant. Réentrance d’observe refusée. Les callbacks sont retenus fortement. Appeler clear lors de la fermeture, notamment si une closure capture l’instance. Pas de parcours GC Python personnalisé dans cet exemple. Usage synchrone monothread, hors garanties temps réel. Comparaison limitée aux booléens Python ordinaires. Aucun binaire précompilé.
