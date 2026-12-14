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



error-whisper-not-found = Whisper est introuvable. Installez-le avec : pip install openai-whisper (nécessite Python + ffmpeg).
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
frame-no-vision = Aucun fournisseur de vision n'est configuré.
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

about = À propos
about-window-title = À propos d’Ultra Captions
about-close = Fermer la fenêtre À propos
close = Fermer
about-created-by = Créé par Demir Ajvazi
about-version = Version 0.1 (ébauche)
about-description = Un éditeur de sous-titres accessible : transcription automatique avec Whisper et réglage des temps au clavier. Fait partie de la famille Ultra de logiciels accessibles.
about-copyright = © 2026 Demir Ajvazi
about-license = Licence : GPL-3.0

language-announce = Langue : { $language }
language-switch = Passer l’interface en { $language }
status-label = État

support-title = Comment soutenir ce projet
support-open-kofi = Ouvrir Ko-fi
support-open-sponsors = Ouvrir GitHub Sponsors
support-copy-account = Copier le numéro de compte bancaire
support-intro = { $app } est gratuit et le restera. S’il vous aide et que vous souhaitez soutenir son développement, il y a trois façons. Votre soutien profite à toute la famille Ultra, pas seulement à ce programme.
support-kofi = 1. PAR CARTE SUR KO-FI (aucun compte requis — le plus simple)
    https://ko-fi.com/ultracreativesuite
    Appuyez sur « Ouvrir Ko-fi », saisissez un montant, appuyez sur « Donate » et payez par carte (Visa ou Mastercard, crédit ou débit) ou PayPal. Aucun compte n’est nécessaire.
support-sponsors = 2. GITHUB SPONSORS (mensuel ou ponctuel)
    https://github.com/sponsors/demirajvazi10-max
    Pour celles et ceux qui ont un compte GitHub (ou qui veulent en créer un — c’est gratuit). Le paiement se fait par carte ordinaire, sans PayPal. Appuyez sur « Ouvrir GitHub Sponsors », connectez-vous, choisissez un montant mensuel ou un paiement unique, saisissez les données de la carte et confirmez (votre banque peut demander une confirmation dans son application ou par code SMS). Le soutien mensuel peut être arrêté à tout moment dans les réglages GitHub (Settings > Billing and licensing).
support-bank = 3. VIREMENT BANCAIRE DEPUIS LA SERBIE
    Bénéficiaire : Demir Ajvazi
    Compte : 265-0000006185877-28
    Banque : Raiffeisen banka
    Motif : Donation for Ultra apps
    Prévoir pour les virements nationaux ; les virements internationaux (SWIFT) coûtent souvent plus en frais qu’un petit don n’en vaut la peine, donc depuis l’étranger Ko-fi est le meilleur choix.
support-thanks = Vous pouvez aussi aider gratuitement : parlez du programme autour de vous, signalez les problèmes ou mettez une étoile au projet sur GitHub. Merci !
status-account-copied = Numéro de compte copié : { $account }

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
settings-whisper-path = Chemin de l'exécutable
settings-whisper-browse = Parcourir…
settings-whisper-help = Le moteur n'est pas inclus. Installez whisper.cpp depuis le paquet de votre distribution ou depuis sa page de versions, puis choisissez l'exécutable ici.
settings-models = Modèles GGML
settings-model-download = Télécharger
settings-model-cached = En cache
settings-model-downloading = Téléchargement…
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
