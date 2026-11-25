# Traducción automática de Google Translate, para French (France) (fr).
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los mensajes con variantes (plurales) están sin traducir, en inglés, a propósito.

app-name = Légendes ultra
app-description = Un éditeur de sous-titres/sous-titres accessible, combinant la transcription automatique Whisper locale avec un timing manuel piloté par le clavier. Fait partie de la suite Ultra de logiciels accessibles.
status-ready = Prêt.
status-loaded = Chargé : { $file }
status-mark-start = Départ marqué à { $time }.
status-mark-end = Fin marquée à { $time }.
status-transcribing = Transcription avec Whisper — cela peut prendre un certain temps pour les fichiers plus longs...
status-transcription-failed = Échec de la transcription : { $error }
status-transcription-done = { $count ->
    [one] Transcription complete: { $count_text } line. Review and adjust timing as needed.
   *[other] Transcription complete: { $count_text } lines. Review and adjust timing as needed.
  }
status-imported = { $count ->
    [one] Imported { $count_text } line from { $file }.
   *[other] Imported { $count_text } lines from { $file }.
  }
status-exported = { $count ->
    [one] Exported { $count_text } line to { $file }.
   *[other] Exported { $count_text } lines to { $file }.
  }
error-whisper-not-found = Chuchotement introuvable. Installez-le avec : pip install openai-whisper (nécessite Python + ffmpeg).
error-whisper-start = Échec du démarrage du processus Whisper.
error-whisper-no-output = Whisper s'est terminé mais n'a produit aucun fichier .srt.
error-open-media = Impossible d'ouvrir le fichier : { $error }
toolbar-open-media = Médias ouverts...
toolbar-open-media-help = Ouvrir le fichier multimédia
toolbar-transcribe = Transcrire avec Whisper
toolbar-transcribe-help = Transcrire des médias avec Whisper
toolbar-import-srt = Importer .srt
toolbar-import-srt-help = Importer le fichier SRT
toolbar-export-srt = Exporter .srt
toolbar-export-srt-help = Exporter le fichier SRT
toolbar-new-line = Nouvelle ligne (Ctrl+N)
toolbar-new-line-help = Ajouter une nouvelle ligne de légende
toolbar-delete-line = Supprimer la ligne
toolbar-delete-line-help = Supprimer la ligne de légende sélectionnée
list-captions = Lignes de légende
column-start = Commencer
column-end = Fin
column-text = Texte
caption-row-label = { $start } à { $end } : { $text }
detail-selected-line = Ligne sélectionnée
detail-text-label = Texte:
detail-text-help = Texte de légende pour la ligne sélectionnée
detail-start-label = Commencer:
detail-end-label = Fin:
mark-start = Marquer Commencer à la position actuelle ( [ )
mark-start-help = Marquer l'heure de début à la position de lecture actuelle
mark-end = Marquer la fin à la position actuelle ( ] )
mark-end-help = Marquer l'heure de fin à la position de lecture actuelle
play-pause = Lecture/Pause (Espace)
play-pause-help = Lire ou mettre en pause la lecture
playback-position = Position de lecture
dialog-filter-media = Fichiers multimédias
dialog-filter-srt = Sous-titre SubRip
dialog-filter-all = Tous les fichiers
about = À propos
about-window-title = À propos des sous-titres ultra
about-close = Fermer la boîte de dialogue
close = Fermer
about-created-by = Créé par Demir Ajvazi
about-version = Version 0.1 (premier squelette)
about-description = Un éditeur de sous-titres et de légendes accessible : transcription automatique avec Whisper et timing réglé depuis le clavier. Fait partie de la famille Ultra de programmes accessibles.
about-copyright = © 2026 Demir Ajvazi
about-license = Licence : GPL-3.0
language-announce = Langue : { $language }
language-switch = Basculez l'interface sur { $language }
status-label = Statut
support-title = Comment soutenir ce projet
support-open-kofi = Kofi ouvert
support-open-sponsors = Commanditaires GitHub ouverts
support-copy-account = Copier le numéro de compte bancaire
support-intro = { $app } est gratuit et restera gratuit. Si cela vous aide et que vous souhaitez accompagner son développement, voici trois pistes. Votre soutien s'adresse à toute la famille d'applications Ultra, pas seulement à celle-ci.
support-kofi = 1. PAR CARTE SUR KO-FI (aucun compte nécessaire – le plus simple)
    https://ko-fi.com/ultracreativesuite
    Appuyez sur « Ouvrir Ko-fi », saisissez un montant, appuyez sur « Faire un don » et payez avec votre carte (Visa ou Mastercard, crédit ou débit) ou PayPal. Vous n'avez pas besoin d'un compte.
support-sponsors = 2. SPONSORS GITHUB (mensuels ou ponctuels)
    https://github.com/sponsors/demirajvazi10-max
    Pour les personnes qui ont un compte GitHub (ou qui en veulent un, c'est gratuit). Payé avec une carte de paiement ordinaire, aucun PayPal n'est nécessaire. Appuyez sur "Ouvrir les sponsors GitHub", connectez-vous, choisissez un montant mensuel ou un paiement unique, saisissez les détails de votre carte et confirmez (votre banque peut vous demander de confirmer dans son application ou avec un code SMS). Le support mensuel peut être annulé à tout moment dans vos paramètres GitHub (Paramètres > Facturation et licences).
support-bank = 3. VIREMENT BANCAIRE DEPUIS LA SERBIE
    Destinataire : Demir Ajvazi
    Compte : 265-0000006185877-28
    Banque : Banque Raiffeisen
    Objectif : Don pour les applications Ultra
    Destiné aux transferts nationaux ; Les transferts internationaux (SWIFT) coûtent généralement plus cher en frais que ne vaut un petit don, donc depuis l'étranger, Ko-fi est le meilleur choix.
support-thanks = Vous pouvez également aider gratuitement : parlez de l'application aux autres, signalez des problèmes ou donnez une étoile au projet sur GitHub. Merci!
status-account-copied = Numéro de compte copié : { $account }
settings-title = Fournisseurs d'IA
settings-base-url = URL de base
settings-api-key = Clé API
settings-model = Modèle
settings-provider-local-whisper = Whisper local (aucune clé nécessaire)
settings-save = Enregistrer les paramètres
settings-hint = Laissez l'adresse vide pour utiliser Whisper local.
status-settings-saved = Paramètres enregistrés.
status-line-count = { $count ->
    [one] { $count_text } caption line
   *[other] { $count_text } caption lines
}
error-missing-key = Un fournisseur distant a besoin d'une clé API.
error-settings = Impossible d'enregistrer les paramètres : { $error }
error-no-media = Aucun fichier multimédia n'est ouvert.
media-info = Informations média sur { $file }
media-duration = Durée : { $duration }
media-no-duration = Durée : inconnue
media-audio = Audio : canaux { $channels } à { $rate } Hz
media-no-audio = Aucune piste audio
media-has-video = Piste vidéo : présente
media-no-video = Piste vidéo : absente
