# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para French (France) (fr).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Reescrita a mano: la versión anterior la escribió el guion de traducción por API, y
# duplicaba la palabra del título («sous-titres/sous-titres») al traducir «subtitle/caption».
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en francés (CLDR: one, other).

app-name = Ultra Captions
app-description = Un éditeur de sous-titres accessible, qui combine la transcription automatique avec Whisper local et le réglage des temps au clavier. Fait partie de la famille Ultra de logiciels accessibles.

status-ready = Prêt.
status-loaded = Chargé : { $file }
status-mark-start = Début marqué à { $time }.
status-mark-snapped = Coupe déplacée vers le mot le plus proche : { $time }
status-mark-snapped-start = Début marqué à { $time } (bord du mot)
status-mark-snapped-end = Fin marquée à { $time } (bord du mot)
status-word-no-fallback = La transcription au niveau du mot n’a pas de solution de repli externe. Si Groq n’est pas disponible, la transcription se fera sans horodatage des mots.
status-mark-end = Fin marquée à { $time }.
status-transcribing = Transcription — cela peut prendre un certain temps pour les fichiers plus longs...
status-transcription-failed = Échec de la transcription : { $error }

status-transcription-done = { $count ->
    [one] Transcription terminée : { $count_text } ligne. Vérifiez et ajustez les temps si nécessaire.
   *[other] Transcription terminée : { $count_text } lignes. Vérifiez et ajustez les temps si nécessaire.
}

status-imported = { $count ->
    [one] { $count_text } ligne importée depuis { $file }.
   *[other] { $count_text } lignes importées depuis { $file }.
}

status-exported = { $count ->
    [one] { $count_text } ligne exportée vers { $file }.
   *[other] { $count_text } lignes exportées vers { $file }.
}

status-exported-without-words = Les marques au niveau des mots ne sont pas enregistrées au format { $format }.



error-whisper-not-found = Moteur Whisper introuvable. Il peut être téléchargé depuis la fenêtre des paramètres, dans Composants locaux ; il s'agit de whisper.cpp, pas de la version Python. Page du projet : https://github.com/ggml-org/whisper.cpp
error-whisper-start = Impossible de démarrer le processus Whisper.
error-whisper-no-output = Whisper s’est terminé mais n’a produit aucun fichier .srt.
error-open-media = Impossible d’ouvrir le fichier : { $error }

toolbar-open-media = Ouvrir un média...
toolbar-open-media-help = Ouvrir un fichier multimédia
toolbar-transcribe = Transcrire les médias
toolbar-transcribe-help = Transcrire le fichier multimédia
toolbar-import-subtitles = Importer des sous-titres
toolbar-import-subtitles-help = Importer un fichier de sous-titres
toolbar-export-subtitles = Exporter les sous-titres
toolbar-export-subtitles-help = Exporter les sous-titres vers un fichier
toolbar-new-line = Nouvelle ligne (Ctrl+N)
toolbar-new-line-help = Ajouter une ligne de sous-titre
toolbar-delete-line = Supprimer la ligne
toolbar-delete-line-help = Supprimer la ligne de sous-titre sélectionnée

list-captions = Lignes de sous-titres
column-start = Début
column-end = Fin
column-text = Texte

caption-row-label = { $number } de { $total } : { $start } à { $end } : { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } de { $total } : { $start } – { $end } { $text }
list-empty-line = Ligne vide
list-line-shortened = { $text }…

words-show = Afficher les mots
words-hide = Masquer les mots
words-count = Mots { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Mots de la ligne { $number } : { $words }
words-hidden = Mots cachés
words-none = Cette ligne n'a pas de mots.

frame-label = Image fixe
frame-label-state = { $label }: { $state }
frame-previous = Image fixe précédente
frame-next = Image fixe suivante
frame-position = Image { $number }, à { $time }
frame-playing = en lecture
frame-paused = en pause à { $time }

timeline-label = Position de lecture
timeline-position = { $position } ou { $duration }
timeline-position-only = Poste { $position }

frame-describe = Décrire l'image fixe
frame-description = Image fixe à { $time } : { $description }
section-media = Médias
section-frame = Cadre
section-edit = Édition
section-translation = Traduction
translation-language = Langue cible : { $language }
translation-tone = Tonalité : { $tone }
translation-tone-formal = Officiel
translation-tone-informal = Informel
translation-tone-neutral = Neutre
translation-tone-tecnico = Technique
translation-tone-literario = Littéraire
translation-glossary = Glossaire de termes, un par ligne, comme terme : traduction
translation-requirements = Exigences personnalisées pour la traduction
translation-button = Traduisez toutes les lignes en { $language }
translation-progress = Progression de la traduction
translation-progress-text = Traduction, lot { $done } de { $total }
translation-empty = Il n’y a pas encore de lignes à traduire.
status-translating = Traduire...
status-translation-done = Traduction terminée : { $translated } lignes traduites, { $failed } échouées.
status-translation-failed = La traduction a échoué : { $error }
status-no-translation-route = Aucun modèle de traduction n'est configuré. Configurez-les dans Paramètres, section 3.
list-row-translation-failed = { $text } (non traduit)
frame-hint = { $frame }. Flèches : déplacez-vous d’une image. Contrôle D : décrivez-le.
frame-no-vision = Aucun fournisseur de vision n'est configuré.
status-focus-failed = L'attention ne s'est pas déplacée vers cette section.
status-describing = Description du cadre...

detail-selected-line = Ligne sélectionnée
detail-text-label = Texte :
detail-text-help = Texte du sous-titre de la ligne sélectionnée
detail-start-label = Début :
detail-end-label = Fin :

mark-start = Marquer le début à la position actuelle ( [ )
mark-start-help = Marquer le début à la position de lecture actuelle
mark-end = Marquer la fin à la position actuelle ( ] )
mark-end-help = Marquer la fin à la position de lecture actuelle

play-pause = Lecture / Pause (Espace)
play-pause-help = Lancer ou mettre en pause la lecture
playback-position = Position de lecture

dialog-filter-media = Fichiers multimédias
dialog-filter-subtitles = Fichiers de sous-titres
dialog-filter-all = Tous les fichiers
dialog-format = Format
dialog-save-as = Enregistrer sous { $format }

close = Fermer

language-announce = Langue : { $language }
language-switch = Passer l’interface en { $language }
menu-settings = Paramètres
menu-interface-language = Langue de l'interface : { $language }
menu-bar-name = Menu Paramètres
status-label = État

settings-title = Fournisseurs d’IA
settings-base-url = URL de base
settings-api-key = Clé d’API
settings-test-connection = Tester la connexion
settings-testing = Test de la connexion...
settings-test-done = Terminé
settings-test-failed = Échec
settings-connection-ok = Connexion réussie. Modèles disponibles : { $count }
settings-connection-error = Erreur : { $reason }
settings-api-key-from-env = Utilisation de la variable d’environnement { $name }
settings-api-key-save = Enregistrer dans le trousseau de clés
settings-api-key-forget = Supprimer du trousseau de clés
settings-api-key-stored = Enregistrée dans le trousseau de clés
settings-model = Modèle
settings-provider-local-whisper = Whisper local (aucune clé nécessaire)
settings-save = Enregistrer les réglages
settings-hint = Laissez l’adresse vide pour utiliser Whisper local.
status-settings-saved = Réglages enregistrés.
status-line-count = { $count ->
    [one] { $count_text } ligne de sous-titre
   *[other] { $count_text } lignes de sous-titre
}
error-missing-key = Un fournisseur distant a besoin d’une clé d’API.
error-settings = Impossible d’enregistrer les réglages : { $error }
error-no-media = Aucun fichier multimédia n’est ouvert.

media-info = Informations sur le média { $file }
media-duration = Durée : { $duration }
media-no-duration = Durée : inconnue
media-audio = Audio : { $channels } canaux à { $rate } Hz
media-no-audio = Aucune piste audio
media-has-video = Piste vidéo : présente
media-no-video = Piste vidéo : absente

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Ajouter un fournisseur
settings-section-providers = 2. Fournisseurs configurés
settings-section-chains = 3. Chaînes de fournisseurs
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Section : { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } sur { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponible
settings-add-pending = remplissez d’abord les champs obligatoires
# El selector de modelos y su estado.
settings-model-selector = Modèle Whisper
settings-model-pending = { $name } : téléchargement en attente
settings-model-downloading-name = { $name } : téléchargement... { $percent } %
settings-model-ready = { $name } : prêt à l’emploi
settings-model-delete = Supprimer le modèle { $name }
settings-model-deleted = Modèle { $name } supprimé
settings-model-delete-failed = Le modèle n’a pas pu être supprimé : { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modèles Whisper






settings-providers = Fournisseurs
settings-provider = Fournisseur
settings-identifier = Identifiant
settings-name = Nom
settings-api-flavour = Dialecte de l’API
settings-credential-kind = Type de données d’authentification
settings-credential-env = Variable d’environnement
settings-credential-keyring = Trousseau de clés du système
settings-credential-none = Aucun (service local)
settings-credential-name = Nom de la variable ou de l’entrée du trousseau
settings-credential-missing = Le nom des données d’authentification est manquant.
settings-capabilities = Capacités
settings-add-provider = Ajouter un fournisseur
settings-edit = Modifier
settings-remove = Supprimer
settings-remove-confirm = Supprimer le fournisseur { $name } ?
settings-cancel = Annuler
settings-remove-yes = Oui, supprimer
settings-remove-no = Non
settings-move-up = Déplacer vers le haut
settings-move-down = Déplacer vers le bas
settings-add-to-chain = Ajouter à la chaîne
settings-no-chain = Aucune chaîne : personne ne la sert encore
settings-ready = Prêt
settings-unavailable = Indisponible : { $reason }
settings-status = État des réglages
settings-saved = Réglages enregistrés.
settings-provider-saved = Fournisseur enregistré.
settings-provider-removed = Fournisseur supprimé.
settings-done = Terminé.
# ── Componentes locales ────────────────────
settings-local-components = Composants locaux
settings-local-intro = Tout ce qui figure sur cette page est téléchargé dans votre propre dossier. Rien n'est installé dans le système.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg est nécessaire pour traiter l'audio et la vidéo. Sans lui, l'application ne peut pas transcrire de fichiers vidéo.
settings-ffmpeg-install = Vérifier ou installer FFmpeg
settings-ffmpeg-installed = Installé dans { $path }
settings-ffmpeg-missing = Introuvable
settings-ffmpeg-downloading = Téléchargement…
settings-ffmpeg-progress = Téléchargement : { $percent } %
settings-ffmpeg-unpacking = Décompression…
settings-whisper-engine = Moteur Whisper
settings-whisper-help = Le moteur n'est pas inclus. Téléchargez-le avec le bouton ci-dessous ou installez murmur.cpp manuellement depuis https://github.com/ggml-org/whisper.cpp. L'application trouve Whisper-cli toute seule : sur le PATH, à côté de l'application, ou à l'endroit où elle a déjà été configurée.
settings-whisper-download = Vérifiez ou téléchargez whisper.cpp
settings-models = Modèles GGML
settings-model-download = Télécharger
settings-model-cached = En cache
settings-model-downloading = Téléchargement…
settings-tree-announce = Arborescence des sections : { $section }
settings-tree-focus-failed = Impossible de déplacer le focus vers l'arborescence des sections.
settings-method-title = Comment l'installer
settings-method-ask = Choisissez la méthode d'installation :
settings-method-download = Téléchargement direct
settings-method-install = Installer
settings-method-none = Aucun outil installé ne sait comment le faire tout seul.
settings-method-failed = { $method } n'a ​​pas pu l'installer : { $reason }. Il a essayé : { $command }
settings-path-added = Dossier ajouté au CHEMIN : { $path } (entrées { $before } -> { $after }).
settings-path-already = Le dossier { $path } était déjà sur le PATH (entrées { $before }).
settings-path-restart = Déconnectez-vous et reconnectez-vous pour que les programmes déjà ouverts le voient.
settings-path-failed = Impossible d'ajouter { $path } au PATH : { $reason }
settings-model-no-engine = Les modèles se trouvent dans le dossier models du moteur Whisper.cpp, le moteur passe donc en premier : utilisez le bouton ci-dessus.
settings-discovery-started = Découverte des capacités du modèle...
settings-discovery-done = Modèles { $models }, { $confirmed } avec une capacité confirmée.
settings-discovery-failed = Fournisseur enregistré, mais ses fonctionnalités n'ont pas pu être découvertes : { $reason }
settings-discovery-no-key = Fournisseur enregistré. Il n’y a pas de clé pour découvrir ses capacités.
settings-chain-title = Chaîne de modèles par compétence
settings-chain-capability = Compétence
settings-chain-capability-name = Compétence en chaîne
settings-chain-add = Ajouter un modèle à la chaîne { $capability }
settings-chain-add-empty = Aucun modèle découvert pour cette compétence. Configurez un fournisseur en Ctrl+1.
settings-chain-empty = Aucun modèle dans la chaîne { $capability } pour l'instant.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Déplacer { $model } de { $provider } vers le haut, priorité { $position }
settings-chain-down = Déplacer { $model } de { $provider } vers le bas, priorité { $position }
settings-chain-remove = Supprimer { $model } de { $provider } de la chaîne
settings-chain-capability-changed = Compétence : { $capability }
settings-chain-model-added = { $model } ajouté à la chaîne { $capability }
settings-chain-model-removed = { $model } retiré de la chaîne
settings-chain-default-model = m
settings-provider-added-cleared = Fournisseur { $id } ajouté. Formulaire effacé.
settings-chain-list-name = Modèles dans la chaîne { $capability }
settings-chain-row-accessible = Modèle { $model }, fournisseur { $provider }, priorité { $position }
settings-saved-reloaded = Enregistré. Le service utilise déjà la nouvelle configuration (révision { $revision }).
settings-saved-without-service = Enregistré. Le service ne fonctionne pas ; il utilisera cette configuration au démarrage.
settings-saved-not-applied = Enregistré, mais le service ne l'a pas appliqué : { $reason }
settings-chain-add-complete = Tous les modèles découverts capables de faire cela sont déjà dans la chaîne. Retirez-en un pour le changer.
transcribe-dialog-title = Transcrire les médias
transcribe-dialog-language = Langue audio
transcribe-action = Transcrire
cancel = Annuler
settings-api-key-add = Ajouter une clé
settings-api-key-manage = Gérer la clé
settings-api-key-create = Créer
settings-api-key-replace = Remplacer
settings-api-key-close = Fermer
settings-api-key-dialog-title = Clé API
settings-api-key-target-env = La variable d'environnement { $name } sera créée
settings-api-key-target-store = Il sera enregistré dans le magasin système sous le nom { $name }.
settings-api-key-present = Il y a déjà une clé dans { $where }
settings-api-key-absent = Il n'y a pas de clé dans { $where }
settings-api-key-needs-name = Donnez d'abord un nom à l'identifiant
settings-api-key-deleted = Clé supprimée
settings-api-key-restart = Redémarrez le service pour qu'il le voie
settings-api-key-not-needed = Ce fournisseur n'utilise pas de clé
