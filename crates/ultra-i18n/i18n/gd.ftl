# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Scottish Gaelic (gd).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# REVISIÓN NATIVA RECOMENDADA: la terminología de interfaz es la mejor que pude sostener, pero no
# tengo la seguridad que sí tengo en otras lenguas de este proyecto.
# Plurales con estructura inglesa (one/other). El gaélico escocés tiene cuatro formas
# (one/two/few/other), así que el 2 (dual) y el 3 al 10 caen en la rama por defecto y quedan
# imperfectos. Las formas gaélicas completas son mejora futura.

app-name = Ultra Captions
app-description = Deasaiche fo-thiotalan ruigsinneach a tha a' càradh tar-sgrìobhadh fèin-obrachail le Whisper ionadail agus suidheachadh ùine bhon mheur-chlàr. Pàirt de theaghlach Ultra de bhathar-bog ruigsinneach.

status-ready = Deiseil.
status-loaded = Luchdaichte: { $file }
status-mark-start = Tòiseachadh air a chomharrachadh aig { $time }.
status-mark-end = Deireadh air a chomharrachadh aig { $time }.
status-transcribing = Tar-sgrìobhadh le Whisper — airson faidhlichean fada faodaidh seo ùine a ghabhail…
status-transcription-failed = Dh'fhàillig an tar-sgrìobhadh: { $error }

status-transcription-done = { $count ->
    [one] Tha an tar-sgrìobhadh deiseil: { $count_text } loidhne. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.
   *[other] Tha an tar-sgrìobhadh deiseil: { $count_text } loidhnichean. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.
}

status-imported = { $count ->
    [one] Chaidh { $count_text } loidhne a thoirt a-steach à { $file }.
   *[other] Chaidh { $count_text } loidhnichean a thoirt a-steach à { $file }.
}

status-exported = { $count ->
    [one] Chaidh { $count_text } loidhne a thoirt a-mach gu { $file }.
   *[other] Chaidh { $count_text } loidhnichean a thoirt a-mach gu { $file }.
}

error-whisper-not-found = Cha deach Whisper a lorg. Stàlaich e le: pip install openai-whisper (feumaidh tu Python + ffmpeg).
error-whisper-start = Cha b' urrainn dhuinn pròiseas Whisper a thòiseachadh.
error-whisper-no-output = Chrìochnaich Whisper, ach cha deach faidhle .srt a chruthachadh.
error-open-media = Cha b' urrainn dhuinn am faidhle fhosgladh: { $error }

toolbar-open-media = Fosgail meadhan...
toolbar-open-media-help = Fosgail faidhle meadhan
toolbar-transcribe = Tar-sgrìobh le Whisper
toolbar-transcribe-help = Tar-sgrìobh meadhan le Whisper
toolbar-import-srt = Ion-phortaich .srt
toolbar-import-srt-help = Ion-phortaich faidhle SRT
toolbar-export-srt = Às-phortaich .srt
toolbar-export-srt-help = Às-phortaich faidhle SRT
toolbar-new-line = Loidhne ùr (Ctrl+N)
toolbar-new-line-help = Cuir loidhne fo-thiotal ùr ris
toolbar-delete-line = Sguab às an loidhne
toolbar-delete-line-help = Sguab às an loidhne fo-thiotal a thagh thu

list-captions = Loidhnichean fo-thiotal
column-start = Tòiseachadh
column-end = Deireadh
column-text = Teacsa

caption-row-label = bho { $start } gu { $end }: { $text }

detail-selected-line = An loidhne a thagh thu
detail-text-label = Teacsa:
detail-text-help = Teacsa fo-thiotal na loidhne a thagh thu
detail-start-label = Tòiseachadh:
detail-end-label = Deireadh:

mark-start = Comharraich an tòiseachadh aig an àite làithreach ( [ )
mark-start-help = Comharraich àm an tòiseachaidh aig an àite cluiche làithreach
mark-end = Comharraich an deireadh aig an àite làithreach ( ] )
mark-end-help = Comharraich àm an deiridh aig an àite cluiche làithreach

play-pause = Cluich / Stad (Beàrn)
play-pause-help = Cluich no cuir stad air
playback-position = Àite cluiche

dialog-filter-media = Faidhlichean meadhan
dialog-filter-srt = Fo-thiotalan SubRip
dialog-filter-all = A h-uile faidhle

about = Mu dheidhinn
about-window-title = Mu dheidhinn Ultra Captions
about-close = Dùin uinneag Mu dheidhinn
close = Dùin
about-created-by = Air a chruthachadh le Demir Ajvazi
about-version = Tionndadh 0.1 (frèam tràth)
about-description = Deasaiche fo-thiotalan ruigsinneach: tar-sgrìobhadh fèin-obrachail le Whisper agus suidheachadh ùine bhon mheur-chlàr. Pàirt de theaghlach Ultra de phrògraman ruigsinneach.
about-copyright = © 2026 Demir Ajvazi
about-license = Ceadachas: GPL-3.0

language-announce = Cànan: { $language }
language-switch = Atharraich an eadar-aghaidh gu { $language }
status-label = Inbhe

support-title = Mar a bheir thu taic don phròiseact seo
support-open-kofi = Fosgail Ko-fi
support-open-sponsors = Fosgail GitHub Sponsors
support-copy-account = Dèan lethbhreac de àireamh a' chunntais bhanca
support-intro = Tha { $app } an-asgaidh agus fuirichidh e mar sin. Ma tha e a' cuideachadh agus ma tha thu airson taic a thoirt don leasachadh, tha trì dòighean ann. Thèid do thaic gu teaghlach iomlan Ultra, chan e dìreach am prògram seo.
support-kofi = 1. LE CÀRT AI KO-FI (chan fheum thu cunntas — as fhasa)
    https://ko-fi.com/ultracreativesuite
    Brùth Fosgail Ko-fi, cuir a-steach suim, brùth Donate agus pàigh leis a' chàrt agad (Visa no Mastercard, creideas no fiachan) no le PayPal. Chan fheum thu cunntas.
support-sponsors = 2. GITHUB SPONSORS (gach mìos no aon turas)
    https://github.com/sponsors/demirajvazi10-max
    Dhaibhsan aig a bheil cunntas GitHub (no a tha ag iarraidh fear a dhèanamh — tha e an-asgaidh). Pàighear le càrt àbhaisteach, gun PayPal. Brùth Fosgail GitHub Sponsors, clàraich a-steach, tagh suim mhìosail no pàigheadh aon-turas, cuir a-steach mion-fhiosrachadh a' chàirt agus dearbhaich e (is dòcha gun iarr am banca agad dearbhadh san app aca no le còd SMS). Faodar an taic mhìosail a stad uair sam bith ann an roghainnean GitHub (Settings > Billing and licensing).
support-bank = 3. GLUASAD BANCA À SEIRBIA
    Neach-faighinn: Demir Ajvazi
    Cunntas: 265-0000006185877-28
    Banca: Raiffeisen banka
    Adhbhar: Donation for Ultra apps
    Airson gluasadan a-staigh; bidh gluasadan eadar-nàiseanta (SWIFT) gu tric a' cosg barrachd ann an cìsean na tha tabhartas beag luachmhor, agus mar sin às an ùir-mhòr 's e Ko-fi an roghainn nas fheàrr.
support-thanks = Faodaidh tu cuideachadh an-asgaidh cuideachd: innis do dhaoine eile mun phrògram, innis mu dhuilgheadasan no thoir rionnag don phròiseact air GitHub. Tapadh leibh!
status-account-copied = Chaidh lethbhreac de àireamh a' chunntais a dhèanamh: { $account }

settings-title = Solaraichean AI
settings-base-url = URL bunaiteach
settings-api-key = Iuchair API
settings-model = Modail
settings-provider-local-whisper = Whisper ionadail (chan fheum iuchair)
settings-save = Sàbhail roghainnean
settings-hint = Fàg an seòladh bàn gus Whisper ionadail a chleachdadh.
status-settings-saved = Chaidh na roghainnean a shàbhaladh.
status-line-count = { $count ->
    [one] { $count_text } loidhne fo-thiotal
   *[other] { $count_text } loidhnichean fo-thiotal
}
error-missing-key = Feumaidh solaraiche air astar iuchair API.
error-settings = Cha b' urrainn dhuinn na roghainnean a shàbhaladh: { $error }
error-no-media = Chan eil faidhle meadhan fosgailte.

media-info = Fiosrachadh meadhan airson { $file }
media-duration = Fad: { $duration }
media-no-duration = Fad: neo-aithnichte
media-audio = Fuaim: { $channels } seanail aig { $rate } Hz
media-no-audio = Gun rian fuaime
media-has-video = Rian bhidio: ann
media-no-video = Rian bhidio: chan ann
