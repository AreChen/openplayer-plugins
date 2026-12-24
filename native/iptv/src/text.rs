//! Indexed by ViewRequest::language_index in SDK order.
//! en-US, zh-CN, zh-Hant, ja-JP, ko-KR, es-ES, pt-BR, fr-FR, de-DE.
type Text = [&'static str; 9];

pub const ADDRESS: Text = [
    "M3U address · HTTP(S)",
    "M3U 地址 · HTTP(S)",
    "M3U 網址 · HTTP(S)",
    "M3U アドレス · HTTP(S)",
    "M3U 주소 · HTTP(S)",
    "Dirección M3U · HTTP(S)",
    "Endereço M3U · HTTP(S)",
    "Adresse M3U · HTTP(S)",
    "M3U-Adresse · HTTP(S)",
];

pub const LOAD: Text = [
    "Load list",
    "加载频道",
    "載入清單",
    "リストを読み込む",
    "목록 불러오기",
    "Cargar lista",
    "Carregar lista",
    "Charger la liste",
    "Liste laden",
];

pub const BAD_ADDRESS: Text = [
    "Enter an HTTP or HTTPS address.",
    "请输入 HTTP 或 HTTPS 地址。",
    "請輸入 HTTP 或 HTTPS 網址。",
    "HTTP または HTTPS のアドレスを入力してください。",
    "HTTP 또는 HTTPS 주소를 입력하세요.",
    "Introduce una dirección HTTP o HTTPS.",
    "Insira um endereço HTTP ou HTTPS.",
    "Saisissez une adresse HTTP ou HTTPS.",
    "Geben Sie eine HTTP- oder HTTPS-Adresse ein.",
];

pub const CANCELLED: Text = [
    "Loading cancelled",
    "已取消加载",
    "已取消載入",
    "読み込みをキャンセルしました",
    "불러오기가 취소되었습니다",
    "Carga cancelada",
    "Carregamento cancelado",
    "Chargement annulé",
    "Laden abgebrochen",
];

pub const INTRO: Text = [
    "Load an M3U list with HTTP(S) streams. The address is saved locally.",
    "加载包含 HTTP(S) 频道的 M3U 列表。地址会保存在本机。",
    "載入含 HTTP(S) 串流的 M3U 清單。網址會儲存在本機。",
    "HTTP(S) ストリームを含む M3U リストを読み込んでください。アドレスは端末に保存されます。",
    "HTTP(S) 스트림이 포함된 M3U 목록을 불러오세요. 주소는 이 기기에 저장됩니다.",
    "Carga una lista M3U con transmisiones HTTP(S). La dirección se guarda en este dispositivo.",
    "Carregue uma lista M3U com transmissões HTTP(S). O endereço será salvo neste dispositivo.",
    "Chargez une liste M3U de flux HTTP(S). L’adresse est enregistrée sur cet appareil.",
    "Laden Sie eine M3U-Liste mit HTTP(S)-Streams. Die Adresse wird lokal gespeichert.",
];

pub const QUERY: Text = [
    "Channel or group",
    "频道或分组",
    "頻道或群組",
    "チャンネルまたはグループ",
    "채널 또는 그룹",
    "Canal o grupo",
    "Canal ou grupo",
    "Chaîne ou groupe",
    "Sender oder Gruppe",
];

#[cfg(not(feature = "host35"))]
pub const SEARCH: Text = [
    "Search",
    "搜索",
    "搜尋",
    "検索",
    "검색",
    "Buscar",
    "Pesquisar",
    "Rechercher",
    "Suchen",
];

pub const ALL_GROUPS: Text = [
    "All groups",
    "所有分组",
    "所有群組",
    "すべてのグループ",
    "모든 그룹",
    "Todos los grupos",
    "Todos os grupos",
    "Tous les groupes",
    "Alle Gruppen",
];

pub const ALL: Text = [
    "All",
    "全部",
    "全部",
    "すべて",
    "전체",
    "Todos",
    "Todos",
    "Tous",
    "Alle",
];

pub const NO_MATCH: Text = [
    "No matching channels. Check the group or search text.",
    "没有匹配的频道，请检查分组或搜索内容。",
    "找不到符合的頻道。請檢查群組或搜尋文字。",
    "該当するチャンネルがありません。グループや検索語を確認してください。",
    "일치하는 채널이 없습니다. 그룹이나 검색어를 확인하세요.",
    "No hay canales que coincidan. Revisa el grupo o la búsqueda.",
    "Nenhum canal encontrado. Verifique o grupo ou o termo de pesquisa.",
    "Aucune chaîne trouvée. Vérifiez le groupe ou les termes de recherche.",
    "Keine passenden Sender. Prüfen Sie die Gruppe oder den Suchbegriff.",
];

pub const CHANNELS: Text = [
    "channels",
    "个频道",
    "個頻道",
    "チャンネル",
    "개 채널",
    "canales",
    "canais",
    "chaînes",
    "Sender",
];

pub const PREVIOUS: Text = [
    "Previous",
    "上一页",
    "上一頁",
    "前へ",
    "이전",
    "Anterior",
    "Anterior",
    "Précédent",
    "Zurück",
];

pub const NEXT: Text = [
    "Next",
    "下一页",
    "下一頁",
    "次へ",
    "다음",
    "Siguiente",
    "Próxima",
    "Suivant",
    "Weiter",
];

pub const SOURCE: Text = [
    "Source",
    "切源",
    "來源",
    "ソース",
    "소스",
    "Fuente",
    "Fonte",
    "Source",
    "Quelle",
];

pub const TOO_LARGE: Text = [
    "List too large. Try a smaller list.",
    "列表过大，请换用更小的列表。",
    "清單過大，請改用較小的清單。",
    "リストが大きすぎます。小さいリストをお試しください。",
    "목록이 너무 큽니다. 더 작은 목록을 사용하세요.",
    "La lista es demasiado grande. Prueba con una más pequeña.",
    "A lista é grande demais. Tente uma lista menor.",
    "La liste est trop volumineuse. Essayez une liste plus petite.",
    "Die Liste ist zu groß. Versuchen Sie es mit einer kleineren Liste.",
];
