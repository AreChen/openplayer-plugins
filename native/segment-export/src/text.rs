//! Indexed by ViewRequest::language_index in SDK order.
//! en-US, zh-CN, zh-Hant, ja-JP, ko-KR, es-ES, pt-BR, fr-FR, de-DE.
type Text = [&'static str; 9];

pub const INTRO: Text = [
    "Open a video to mark a range.",
    "请先打开视频，再选取片段。",
    "請先開啟影片，再選取片段。",
    "動画を開いて範囲を指定してください。",
    "동영상을 열고 구간을 지정하세요.",
    "Abre un vídeo para marcar un intervalo.",
    "Abra um vídeo para marcar um trecho.",
    "Ouvrez une vidéo pour délimiter un extrait.",
    "Öffnen Sie ein Video, um einen Abschnitt zu markieren.",
];

pub const START: Text = [
    "Start · hh:mm:ss.mmm",
    "起点 · 时:分:秒.毫秒",
    "起點 · 時:分:秒.毫秒",
    "開始 · 時:分:秒.ミリ秒",
    "시작 · 시:분:초.밀리초",
    "Inicio · hh:mm:ss.mmm",
    "Início · hh:mm:ss.mmm",
    "Début · hh:mm:ss.mmm",
    "Anfang · hh:mm:ss.mmm",
];

pub const END: Text = [
    "End · hh:mm:ss.mmm",
    "终点 · 时:分:秒.毫秒",
    "終點 · 時:分:秒.毫秒",
    "終了 · 時:分:秒.ミリ秒",
    "끝 · 시:분:초.밀리초",
    "Fin · hh:mm:ss.mmm",
    "Fim · hh:mm:ss.mmm",
    "Fin · hh:mm:ss.mmm",
    "Ende · hh:mm:ss.mmm",
];

pub const MARK_IN: Text = [
    "Mark in",
    "标记起点",
    "標記起點",
    "開始点を設定",
    "시작점 지정",
    "Marcar inicio",
    "Marcar início",
    "Marquer le début",
    "Anfang setzen",
];

pub const MARK_OUT: Text = [
    "Mark out",
    "标记终点",
    "標記終點",
    "終了点を設定",
    "종료점 지정",
    "Marcar fin",
    "Marcar fim",
    "Marquer la fin",
    "Ende setzen",
];

pub const WHOLE: Text = [
    "Whole",
    "整片",
    "整部影片",
    "動画全体",
    "전체 영상",
    "Vídeo completo",
    "Vídeo inteiro",
    "Vidéo entière",
    "Ganzes Video",
];

pub const CONTAINER: Text = [
    "Container · H.264",
    "封装格式 · H.264",
    "容器格式 · H.264",
    "コンテナ · H.264",
    "컨테이너 · H.264",
    "Contenedor · H.264",
    "Contêiner · H.264",
    "Conteneur · H.264",
    "Container · H.264",
];

#[cfg(not(feature = "host35"))]
pub const DURATION: Text = [
    "Duration",
    "时长",
    "長度",
    "長さ",
    "길이",
    "Duración",
    "Duração",
    "Durée",
    "Dauer",
];

#[cfg(not(feature = "host35"))]
pub const INVALID_RANGE: Text = [
    "Choose at least 0.1 s within this video.",
    "请选取视频范围内至少 0.1 秒的片段。",
    "請在影片中選取至少 0.1 秒的片段。",
    "動画内で 0.1 秒以上の範囲を選択してください。",
    "동영상에서 0.1초 이상의 구간을 선택하세요.",
    "Elige al menos 0,1 s del vídeo.",
    "Selecione pelo menos 0,1 s do vídeo.",
    "Sélectionnez au moins 0,1 s de la vidéo.",
    "Wählen Sie mindestens 0,1 s des Videos aus.",
];

pub const QUEUE: Text = [
    "Add to queue",
    "加入队列",
    "加入佇列",
    "キューに追加",
    "대기열에 추가",
    "Añadir a la cola",
    "Adicionar à fila",
    "Ajouter à la file",
    "Zur Warteschlange hinzufügen",
];

pub const SAVED: Text = [
    "Export saved",
    "导出已保存",
    "已儲存匯出檔案",
    "書き出したファイルを保存しました",
    "내보낸 파일을 저장했습니다",
    "Exportación guardada",
    "Exportação salva",
    "Export enregistré",
    "Export gespeichert",
];

pub const CANCELLED: Text = [
    "Export cancelled",
    "导出已取消",
    "已取消匯出",
    "書き出しをキャンセルしました",
    "내보내기를 취소했습니다",
    "Exportación cancelada",
    "Exportação cancelada",
    "Export annulé",
    "Export abgebrochen",
];
