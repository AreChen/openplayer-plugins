//! Indexed by ViewRequest::language_index in SDK order.
//! en-US, zh-CN, zh-Hant, ja-JP, ko-KR, es-ES, pt-BR, fr-FR, de-DE.
type Text = [&'static str; 9];

pub const BAD_ADDRESS: Text = [
    "Check the addresses and the 16-view limit.",
    "请检查地址格式，总路数不能超过 16。",
    "請檢查網址格式，畫面總數不可超過 16。",
    "アドレスと画面数の上限（16）を確認してください。",
    "주소가 올바른지, 화면이 16개를 넘지 않는지 확인하세요.",
    "Revisa las direcciones y el límite de 16 vistas.",
    "Verifique os endereços e o limite de 16 telas.",
    "Vérifiez les adresses et la limite de 16 vues.",
    "Prüfen Sie die Adressen und die Obergrenze von 16 Ansichten.",
];

pub const BAD_TIME: Text = [
    "Use seconds or a time such as 01:30.",
    "请输入秒数或时间，例如 01:30。",
    "請輸入秒數或時間，例如 01:30。",
    "秒数または 01:30 のような時刻を入力してください。",
    "초 단위 숫자나 01:30과 같은 시간을 입력하세요.",
    "Usa segundos o un tiempo como 01:30.",
    "Use segundos ou um tempo como 01:30.",
    "Indiquez une durée en secondes ou au format 01:30.",
    "Geben Sie Sekunden oder eine Zeit wie 01:30 ein.",
];

pub const SOURCES: Text = [
    "Sources",
    "播放源",
    "播放來源",
    "ソース",
    "소스",
    "Fuentes",
    "Fontes",
    "Sources",
    "Quellen",
];

pub const LAYOUT: Text = [
    "Layout",
    "布局",
    "版面配置",
    "レイアウト",
    "레이아웃",
    "Diseño",
    "Layout",
    "Disposition",
    "Layout",
];

pub const CONTROLS: Text = [
    "Controls",
    "控制",
    "控制",
    "操作",
    "제어",
    "Controles",
    "Controles",
    "Commandes",
    "Steuerung",
];

pub const FILES: Text = [
    "Open files",
    "本地视频",
    "開啟檔案",
    "ファイルを開く",
    "파일 열기",
    "Abrir archivos",
    "Abrir arquivos",
    "Ouvrir des fichiers",
    "Dateien öffnen",
];

pub const ADD_URL: Text = [
    "Add URL",
    "网络流",
    "新增網址",
    "URL を追加",
    "URL 추가",
    "Añadir URL",
    "Adicionar URL",
    "Ajouter une URL",
    "URL hinzufügen",
];

#[cfg(feature = "host35")]
pub const URLS: Text = [
    "Stream URLs · one per line or separated by spaces",
    "网络地址 · 换行或空格分隔",
    "串流網址 · 每行一個或以空格分隔",
    "配信 URL · 改行またはスペースで区切る",
    "스트림 URL · 줄 바꿈 또는 공백으로 구분",
    "URL de las transmisiones · una por línea o separadas por espacios",
    "URLs das transmissões · uma por linha ou separadas por espaços",
    "URL des flux · une par ligne ou séparées par des espaces",
    "Stream-URLs · eine pro Zeile oder durch Leerzeichen getrennt",
];

#[cfg(not(feature = "host35"))]
pub const URLS_LEGACY: Text = [
    "Stream URLs · separate with spaces",
    "网络地址 · 多个地址用空格分隔",
    "串流網址 · 以空格分隔",
    "配信 URL · スペースで区切る",
    "스트림 URL · 공백으로 구분",
    "URL de las transmisiones · separadas por espacios",
    "URLs das transmissões · separadas por espaços",
    "URL des flux · séparées par des espaces",
    "Stream-URLs · durch Leerzeichen getrennt",
];

pub const CONNECT: Text = [
    "Connect",
    "连接播放",
    "連線播放",
    "接続",
    "연결",
    "Conectar",
    "Conectar",
    "Se connecter",
    "Verbinden",
];

#[cfg(feature = "host35")]
pub const LIMIT: Text = [
    "Close a view to add a source.",
    "已达 16 路上限，请先关闭一个画面。",
    "請先關閉一個畫面再新增來源。",
    "ソースを追加するには画面を 1 つ閉じてください。",
    "소스를 추가하려면 화면 하나를 닫으세요.",
    "Cierra una vista para añadir otra fuente.",
    "Feche uma tela para adicionar outra fonte.",
    "Fermez une vue pour ajouter une source.",
    "Schließen Sie eine Ansicht, um eine Quelle hinzuzufügen.",
];

pub const GET_STARTED: Text = [
    "Get started",
    "开始观看",
    "開始觀看",
    "視聴を開始",
    "시청 시작",
    "Empezar",
    "Começar",
    "Premiers pas",
    "Erste Schritte",
];

pub const INTRO: Text = [
    "Drop videos here or open multiple files. Add up to 16 views.",
    "拖入视频或一次选择多个文件，最多同时观看 16 路。",
    "將影片拖曳至此或一次開啟多個檔案，最多可同時觀看 16 個畫面。",
    "動画をここにドロップするか、複数のファイルを開いてください。最大 16 画面まで表示できます。",
    "동영상을 여기로 끌어 놓거나 여러 파일을 여세요. 최대 16개 화면을 볼 수 있습니다.",
    "Suelta vídeos aquí o abre varios archivos. Puedes añadir hasta 16 vistas.",
    "Arraste vídeos para cá ou abra vários arquivos. Adicione até 16 telas.",
    "Déposez des vidéos ici ou ouvrez plusieurs fichiers. Vous pouvez ajouter jusqu’à 16 vues.",
    "Videos hier ablegen oder mehrere Dateien öffnen. Bis zu 16 Ansichten sind möglich.",
];

pub const VIEWS: Text = [
    "Views",
    "当前画面",
    "目前畫面",
    "画面数",
    "화면 수",
    "Vistas",
    "Telas",
    "Vues",
    "Ansichten",
];

pub const FAILED: Text = [
    "Failed",
    "失败",
    "失敗",
    "失敗",
    "실패",
    "Error",
    "Falha",
    "Échec",
    "Fehlgeschlagen",
];

pub const ENDED: Text = [
    "Ended",
    "已结束",
    "已結束",
    "終了",
    "종료됨",
    "Finalizado",
    "Encerrado",
    "Terminé",
    "Beendet",
];

pub const PAUSED: Text = [
    "Paused",
    "已暂停",
    "已暫停",
    "一時停止中",
    "일시 정지됨",
    "En pausa",
    "Em pausa",
    "En pause",
    "Pausiert",
];

pub const RETRYING: Text = [
    "Retrying",
    "重连中",
    "重新連線中",
    "再接続中",
    "재연결 중",
    "Reconectando",
    "Reconectando",
    "Reconnexion",
    "Erneuter Versuch",
];

pub const OPENING: Text = [
    "Opening",
    "连接中",
    "連線中",
    "接続中",
    "연결 중",
    "Conectando",
    "Conectando",
    "Connexion",
    "Verbindungsaufbau",
];

pub const LISTENING: Text = [
    "Listening",
    "收听中",
    "收聽中",
    "音声出力中",
    "소리 재생 중",
    "Con audio",
    "Com áudio",
    "Son activé",
    "Mit Ton",
];

pub const PLAYING: Text = [
    "Playing",
    "播放中",
    "播放中",
    "再生中",
    "재생 중",
    "Reproduciendo",
    "Reproduzindo",
    "Lecture",
    "Wiedergabe",
];

pub const GESTURES: Text = [
    "Click to listen. Double-click to zoom. Drag to move the window, or hold Shift and drag to swap views.",
    "单击收听，双击放大。拖动画面移动窗口，按住 Shift 拖动可交换位置。",
    "按一下即可收聽，按兩下可放大。拖曳可移動視窗，按住 Shift 拖曳可交換畫面。",
    "クリックで音声を選択、ダブルクリックで拡大。ドラッグでウィンドウを移動し、Shift を押しながらドラッグすると画面を入れ替えます。",
    "클릭하면 소리가 나고 두 번 클릭하면 확대됩니다. 드래그하여 창을 옮기거나 Shift를 누른 채 드래그하여 화면을 맞바꾸세요.",
    "Haz clic para escuchar y doble clic para ampliar. Arrastra para mover la ventana o mantén Mayús al arrastrar para intercambiar vistas.",
    "Clique para ouvir e clique duas vezes para ampliar. Arraste para mover a janela ou pressione Shift e arraste para trocar as telas de lugar.",
    "Cliquez pour écouter, double-cliquez pour agrandir. Faites glisser pour déplacer la fenêtre ou maintenez Maj enfoncée en glissant pour permuter les vues.",
    "Klicken für Ton, doppelklicken zum Vergrößern. Ziehen verschiebt das Fenster. Mit gedrückter Umschalttaste tauschen Sie beim Ziehen die Ansichten.",
];

pub const COLUMNS: Text = [
    "Columns",
    "每行画面数",
    "每列畫面數",
    "列数",
    "열 수",
    "Columnas",
    "Colunas",
    "Colonnes",
    "Spalten",
];

pub const AUTO: Text = [
    "Auto",
    "自动",
    "自動",
    "自動",
    "자동",
    "Automático",
    "Automático",
    "Auto",
    "Automatisch",
];

pub const AUTO_HINT: Text = [
    "Auto adapts to your window and the number of views.",
    "自动布局会根据窗口大小和播放路数调整。",
    "自動配置會依視窗大小和畫面數量調整。",
    "自動配置では、ウィンドウの大きさと画面数に合わせて調整します。",
    "자동 배치는 창 크기와 화면 수에 맞춰 조정됩니다.",
    "El diseño automático se adapta al tamaño de la ventana y al número de vistas.",
    "O layout automático se ajusta à janela e ao número de telas.",
    "La disposition automatique s’adapte à la taille de la fenêtre et au nombre de vues.",
    "Das automatische Layout passt sich an Fenstergröße und Anzahl der Ansichten an.",
];

pub const GAPLESS: Text = [
    "Remove gaps",
    "无间距排列",
    "移除間距",
    "隙間をなくす",
    "간격 제거",
    "Quitar espacios",
    "Remover espaços",
    "Supprimer les espaces",
    "Abstände entfernen",
];

pub const STATISTICS: Text = [
    "Playback statistics",
    "显示性能统计",
    "播放統計資料",
    "再生統計",
    "재생 통계",
    "Estadísticas de reproducción",
    "Estatísticas de reprodução",
    "Statistiques de lecture",
    "Wiedergabestatistik",
];

pub const STATS_HINT: Text = [
    "See decoder, output rate and dropped frames on each video.",
    "查看各路解码方式、实际提交帧率和丢帧数。",
    "查看各影片的解碼器、輸出影格率和掉格數。",
    "動画ごとにデコーダー、出力フレームレート、ドロップフレーム数を表示します。",
    "각 동영상의 디코더, 출력 프레임 속도, 누락된 프레임 수를 표시합니다.",
    "Consulta el decodificador, la tasa de salida y los fotogramas perdidos de cada vídeo.",
    "Veja o decodificador, a taxa de saída e os quadros perdidos de cada vídeo.",
    "Affichez le décodeur, la cadence de sortie et les images perdues pour chaque vidéo.",
    "Decoder, Ausgabebildrate und ausgelassene Bilder für jedes Video anzeigen.",
];

pub const RESET: Text = [
    "Reset layout",
    "恢复默认布局",
    "重設版面配置",
    "レイアウトをリセット",
    "레이아웃 초기화",
    "Restablecer diseño",
    "Redefinir layout",
    "Réinitialiser la disposition",
    "Layout zurücksetzen",
];

pub const ALL_VIEWS: Text = [
    "All views",
    "全部画面",
    "所有畫面",
    "すべての画面",
    "모든 화면",
    "Todas las vistas",
    "Todas as telas",
    "Toutes les vues",
    "Alle Ansichten",
];

pub const PLAY: Text = [
    "Play",
    "播放",
    "播放",
    "再生",
    "재생",
    "Reproducir",
    "Reproduzir",
    "Lire",
    "Wiedergeben",
];

pub const PAUSE: Text = [
    "Pause",
    "暂停",
    "暫停",
    "一時停止",
    "일시 정지",
    "Pausar",
    "Pausar",
    "Pause",
    "Pause",
];

pub const MUTE: Text = [
    "Mute",
    "静音",
    "靜音",
    "ミュート",
    "음소거",
    "Silenciar",
    "Silenciar",
    "Couper le son",
    "Stummschalten",
];

pub const LOCAL_VIDEOS: Text = [
    "Local videos",
    "本地视频",
    "本機影片",
    "ローカル動画",
    "로컬 동영상",
    "Vídeos locales",
    "Vídeos locais",
    "Vidéos locales",
    "Lokale Videos",
];

pub const POSITION: Text = [
    "Position · seconds or hh:mm:ss",
    "定位到 · 秒数或 00:00:00",
    "跳至 · 秒數或 00:00:00",
    "再生位置 · 秒または時:分:秒",
    "재생 위치 · 초 또는 시:분:초",
    "Posición · segundos o hh:mm:ss",
    "Posição · segundos ou hh:mm:ss",
    "Position · secondes ou hh:mm:ss",
    "Position · Sekunden oder hh:mm:ss",
];

pub const SEEK: Text = [
    "Seek together",
    "同步跳转",
    "同步跳轉",
    "一斉に移動",
    "동시에 이동",
    "Saltar a la vez",
    "Avançar em conjunto",
    "Aller à la même position",
    "Gemeinsam springen",
];

pub const SHORTCUTS: Text = [
    "Shortcuts",
    "快捷键",
    "快速鍵",
    "ショートカット",
    "단축키",
    "Atajos de teclado",
    "Atalhos",
    "Raccourcis",
    "Tastenkürzel",
];

pub const KEYS: Text = [
    "← / →    Seek −5 / +5 seconds\n↑ / ↓    Adjust volume\nCtrl + arrows    Select a view\nSpace    Play / pause selection\nShift + Space    Play / pause all\nMiddle-click / F11    Full screen\nShift + drag    Swap views\nEsc    Restore view",
    "← / →　后退 / 前进 5 秒\n↑ / ↓　调节音量\nCtrl + 方向键　切换收听\n空格　播放 / 暂停选中画面\nShift + 空格　播放 / 暂停全部\n鼠标中键 / F11　切换全屏\nShift + 拖动　交换画面\nEsc　还原画面",
    "← / →　倒退 / 快轉 5 秒\n↑ / ↓　調整音量\nCtrl + 方向鍵　選取畫面\n空白鍵　播放 / 暫停選取的畫面\nShift + 空白鍵　播放 / 暫停全部\n滑鼠中鍵 / F11　全螢幕\nShift + 拖曳　交換畫面\nEsc　還原畫面",
    "← / →　5 秒戻る / 進む\n↑ / ↓　音量調整\nCtrl + 矢印　画面を選択\nスペース　選択画面を再生 / 一時停止\nShift + スペース　すべて再生 / 一時停止\n中クリック / F11　全画面表示\nShift + ドラッグ　画面の入れ替え\nEsc　画面を元に戻す",
    "← / →　5초 뒤로 / 앞으로\n↑ / ↓　음량 조절\nCtrl + 방향키　화면 선택\n스페이스　선택 화면 재생 / 일시 정지\nShift + 스페이스　전체 재생 / 일시 정지\n가운데 클릭 / F11　전체 화면\nShift + 드래그　화면 맞바꾸기\nEsc　화면 복원",
    "← / →    Retroceder / avanzar 5 s\n↑ / ↓    Ajustar volumen\nCtrl + flechas    Elegir vista\nEspacio    Reproducir / pausar selección\nMayús + Espacio    Reproducir / pausar todo\nClic central / F11    Pantalla completa\nMayús + arrastrar    Intercambiar vistas\nEsc    Restaurar vista",
    "← / →    Voltar / avançar 5 s\n↑ / ↓    Ajustar volume\nCtrl + setas    Escolher tela\nEspaço    Reproduzir / pausar seleção\nShift + Espaço    Reproduzir / pausar tudo\nClique do meio / F11    Tela cheia\nShift + arrastar    Trocar telas de lugar\nEsc    Restaurar tela",
    "← / →    Reculer / avancer de 5 s\n↑ / ↓    Régler le volume\nCtrl + flèches    Choisir une vue\nEspace    Lecture / pause de la sélection\nMaj + Espace    Lecture / pause de toutes les vues\nClic du milieu / F11    Plein écran\nMaj + glisser    Permuter les vues\nÉchap    Rétablir la vue",
    "← / →    5 s zurück / vor\n↑ / ↓    Lautstärke ändern\nStrg + Pfeiltasten    Ansicht wählen\nLeertaste    Auswahl abspielen / pausieren\nUmschalt + Leertaste    Alle abspielen / pausieren\nMittelklick / F11    Vollbild\nUmschalt + Ziehen    Ansichten tauschen\nEsc    Ansicht wiederherstellen",
];

pub const CONFIRM_CLOSE: Text = [
    "Close all views and remove all sources?",
    "关闭全部画面并清空播放源？",
    "要關閉所有畫面並移除全部來源嗎？",
    "すべての画面を閉じてソースを削除しますか？",
    "모든 화면을 닫고 모든 소스를 삭제할까요?",
    "¿Cerrar todas las vistas y quitar todas las fuentes?",
    "Fechar todas as telas e remover todas as fontes?",
    "Fermer toutes les vues et retirer toutes les sources ?",
    "Alle Ansichten schließen und alle Quellen entfernen?",
];

pub const CANCEL: Text = [
    "Cancel",
    "取消",
    "取消",
    "キャンセル",
    "취소",
    "Cancelar",
    "Cancelar",
    "Annuler",
    "Abbrechen",
];

pub const CLOSE_ALL: Text = [
    "Close all",
    "确认关闭",
    "全部關閉",
    "すべて閉じる",
    "모두 닫기",
    "Cerrar todo",
    "Fechar tudo",
    "Tout fermer",
    "Alle schließen",
];

pub const CLOSE_VIEWS: Text = [
    "Close all views",
    "关闭全部画面",
    "關閉所有畫面",
    "すべての画面を閉じる",
    "모든 화면 닫기",
    "Cerrar todas las vistas",
    "Fechar todas as telas",
    "Fermer toutes les vues",
    "Alle Ansichten schließen",
];
