(() => {
  "use strict";

  const API_TOKEN =
    document.querySelector('meta[name="mt-token"]')?.getAttribute("content") || "";

  const ICONS = {
    plus: '<path d="M5 12h14"/><path d="M12 5v14"/>',
    magnet: '<path d="m6 15-4-4 6.75-6.77a7.79 7.79 0 0 1 11 11L13 22l-4-4 6.39-6.36a2.14 2.14 0 0 0-3-3L6 15"/><path d="m5 8 4 4"/><path d="m12 15 4 4"/>',
    play: '<polygon points="6 4 20 12 6 20 6 4" fill="currentColor" stroke="none"/>',
    pause: '<rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none"/><rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none"/>',
    "folder-open": '<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>',
    folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    file: '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/>',
    "file-down": '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M12 18v-6"/><path d="m9 15 3 3 3-3"/>',
    "file-plus-2": '<path d="M4 22h14a2 2 0 0 0 2-2V7l-5-5H6a2 2 0 0 0-2 2v4"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M3 15h6"/><path d="M6 12v6"/>',
    "trash-2": '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
    search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
    "layout-grid": '<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>',
    list: '<line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/>',
    palette: '<circle cx="13.5" cy="6.5" r=".6" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".6" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".6" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".6" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/>',
    settings: '<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
    globe: '<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>',
    x: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
    "arrow-down": '<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>',
    "arrow-up": '<path d="M12 19V5"/><path d="m5 12 7-7 7 7"/>',
    "hard-drive": '<line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/>',
    gauge: '<path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/>',
    copy: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
    "chevron-up": '<path d="m18 15-6-6-6 6"/>',
    "chevron-down": '<path d="m6 9 6 6 6-6"/>',
    "chevron-right": '<path d="m9 18 6-6-6-6"/>',
    "play-circle": '<circle cx="12" cy="12" r="10"/><polygon points="10 8 16 12 10 16 10 8" fill="currentColor" stroke="none"/>',
    "external-link": '<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
    monitor: '<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>',
    tag: '<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".7" fill="currentColor"/>',
    layers: '<path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/>',
    "check-circle": '<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>',
    check: '<path d="M20 6 9 17l-5-5"/>',
    activity: '<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2"/>',
    alert: '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
    film: '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M7 3v18"/><path d="M3 7.5h4"/><path d="M3 12h18"/><path d="M3 16.5h4"/><path d="M17 3v18"/><path d="M17 7.5h4"/><path d="M17 16.5h4"/>',
    users: '<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/>',
    clock: '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
    info: '<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>',
    pencil: '<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/><path d="m15 5 4 4"/>',
    "refresh-cw": '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  };

  function svgInner(name) {
    return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">${ICONS[name] || ""}</svg>`;
  }

  function svgIcon(name, cls = "") {
    return `<span class="ico ${cls}">${svgInner(name)}</span>`;
  }

  function hydrateStaticIcons() {
    document.querySelectorAll("[data-ico]").forEach((el) => {
      el.innerHTML = svgInner(el.getAttribute("data-ico"));
    });
  }

  // =========================================================================
  // Localization
  // =========================================================================
  const I18N = {
    ru: {
      menu_file: "Файл",
      menu_add_torrent: "Добавить .torrent-файл...",
      menu_add_magnet: "Добавить Magnet / URL...",
      menu_quit: "Выход",
      menu_transfers: "Передачи",
      menu_view: "Вид",
      menu_tools: "Инструменты",
      menu_help: "Справка",
      add_torrent: "Добавить",
      add_torrent_tip: "Добавить .torrent-файл (Ctrl+O)",
      add_magnet_tip: "Добавить Magnet-ссылку или URL (Ctrl+M)",
      resume_sel: "Возобновить",
      pause_sel: "Пауза",
      open_folder: "Открыть папку",
      delete_sel: "Удалить",
      search_placeholder: "Фильтр...",
      clear_search: "Очистить поиск",
      status_starting: "Запуск...",
      player_title: "Воспроизведение",
      view_cards: "Карточки",
      view_table: "Таблица",
      create_torrent: "Создать .torrent...",
      settings: "Настройки...",
      resume_all: "Возобновить все",
      pause_all: "Приостановить все",
      toggle_sidebar: "Боковая панель",
      toggle_drawer_lbl: "Панель подробностей",
      about: "О программе",
      cb_detected: "Magnet-ссылка в буфере:",
      add_now: "Добавить",
      dismiss: "Скрыть",
      section_transfers: "Статус",
      section_categories: "Категории",
      add_category: "Новая категория",
      cat_name_ph: "Название...",
      empty_title: "Нет активных загрузок",
      empty_desc: "Перетащите .torrent-файл в окно или добавьте торрент через панель инструментов.",
      open_torrent: "Добавить .torrent",
      paste_magnet: "Вставить Magnet",
      paste_btn: "Вставить",
      no_match: "Ничего не найдено",
      reset_filters: "Сбросить фильтр",
      tab_general: "Общее",
      tab_files: "Файлы",
      tab_peers: "Пиры",
      tab_trackers: "Трекеры",
      tab_graph: "Скорость",
      tab_logs: "Журнал",
      toggle_drawer: "Свернуть / развернуть",
      download: "Загрузка",
      upload: "Отдача",
      peak: "Масштаб",
      copy_logs: "Копировать",
      clear_logs: "Очистить",
      speed_limit: "Лимит",
      dl_limit_title: "Ограничение загрузки",
      unlimited: "Без ограничений",
      alt_speed_on: "Альтернативный лимит",
      alt_speed_off: "Отключить альтернативный лимит",
      dnd_drop_title: "Отпустите .torrent-файл для добавления",
      modal_add_torrent: "Добавление торрента",
      modal_add_magnet: "Добавить по ссылке",
      save_path: "Папка сохранения",
      browse: "Обзор...",
      category: "Категория",
      create_subfolder: "Создать папку с названием торрента",
      create_subfolder_def: "Создавать папку с названием торрента",
      create_subfolder_sub: "При выборе C:\\ автоматически создастся папка C:\\Название_торрента",
      add_paused: "Добавить приостановленным",
      overwrite_files: "Перезаписать существующие файлы",
      select_all: "Все",
      select_none: "Снять",
      filter_files: "Фильтр...",
      cancel: "Отмена",
      close: "Закрыть",
      add: "Добавить",
      save: "Сохранить",
      delete: "Удалить",
      start_download: "Скачать",
      magnet_label: "Magnet-ссылки, URL или Info-Hash (по одной на строку)",
      modal_delete: "Удаление торрента",
      delete_files_disk: "Также удалить скачанные файлы с диска",
      source_path: "Исходный файл или папка",
      file: "Файл...",
      folder: "Папка...",
      save_as: "Сохранить как",
      trackers_label: "Трекеры (по одному на строку)",
      piece_size: "Размер куска",
      auto_opt: "Авто",
      comment: "Комментарий",
      private_torrent: "Частный торрент",
      seed_after: "Начать раздачу после создания",
      abort: "Прервать",
      create_btn: "Создать",
      player_hint: "Потоковое чтение по HTTP Range. Для AVI/MKV/AC3 скопируйте ссылку в VLC или MPV.",
      copy_vlc: "Ссылка для VLC",
      open_external: "Открыть в браузере",
      settings_title: "Настройки",
      stab_downloads: "Загрузки",
      stab_connection: "Подключение",
      stab_speed: "Скорость",
      stab_appearance: "Интерфейс",
      stab_system: "Система",
      default_dl_dir: "Папка загрузок по умолчанию",
      auto_trackers: "Добавлять публичные трекеры",
      auto_trackers_sub: "Дополняет список трекеров открытыми узлами при добавлении торрента",
      start_paused_def: "Добавлять приостановленными",
      start_paused_sub: "Не запускать скачивание автоматически",
      overwrite_def: "Перезаписывать существующие файлы",
      overwrite_sub: "Разрешить перехеширование и докачку поверх существующих данных",
      confirm_del: "Подтверждать удаление",
      confirm_del_sub: "Показывать диалог подтверждения при удалении",
      port_range: "Диапазон портов входящих соединений",
      random_port: "Случайный",
      dht_sub: "Распределённая хеш-таблица для поиска пиров без трекеров",
      upnp_sub: "Автоматический проброс портов на маршрутизаторе",
      utp_sub: "Обмен данными поверх UDP",
      lsd_sub: "Поиск пиров в локальной сети",
      ipv4_only: "Только IPv4",
      ipv4_sub: "Не использовать IPv6-соединения",
      global_limits: "Обычный режим (0 — без ограничений)",
      dl_limit_kib: "Загрузка (КБ/с)",
      ul_limit_kib: "Отдача (КБ/с)",
      alt_limits: "Альтернативный режим",
      alt_dl_kib: "Загрузка (КБ/с)",
      alt_ul_kib: "Отдача (КБ/с)",
      theme_label: "Тема оформления",
      theme_dark: "Тёмная",
      theme_contrast: "Контрастная",
      theme_slate: "Сланцевая",
      theme_light: "Светлая",
      language: "Язык",
      view_mode_lbl: "Отображение списка",
      marquee_mode_lbl: "Бегущая строка для длинных названий",
      marquee_hover: "При наведении и выделении",
      marquee_always: "Всегда",
      marquee_off: "Выключена",
      ui_scale_lbl: "Масштаб интерфейса",
      sort_by: "Сортировка",
      sort_dir: "Направление сортировки",
      col_name: "Название",
      col_size: "Размер",
      col_progress: "Прогресс",
      col_state: "Статус",
      col_seeds: "Сиды",
      col_peers: "Пиры",
      col_dl: "Загрузка",
      col_ul: "Отдача",
      col_eta: "Осталось",
      col_ratio: "Рейтинг",
      graph_scope_all: "Общая",
      graph_scope_sel: "Выбранный",
      log_lvl_all: "Все",
      log_lvl_warn: "Предупр.",
      log_lvl_err: "Ошибки",
      log_search_ph: "Поиск в журнале...",
      ul_limit_title: "Ограничение отдачи",
      sort_name: "По имени",
      sort_size_desc: "Размер ↓",
      sort_size_asc: "Размер ↑",
      clear_btn: "Очистить",
      cat_modal_add: "Новая категория",
      cat_name_lbl: "Название",
      cat_dir_lbl: "Папка сохранения по умолчанию (необязательно)",
      cat_dir_ph: "Использовать общую папку загрузок",
      cat_del_title: "Удаление категории",
      cb_watch: "Отслеживать Magnet в буфере обмена",
      cb_watch_sub: "Предлагать добавление при копировании magnet-ссылки",
      win_assoc_title: "Ассоциация magnet: и .torrent",
      win_assoc_desc: "Запись выполняется в ветку текущего пользователя (HKCU), права администратора не требуются.",
      win_assoc_btn: "Назначить обработчиком",
      win_unassoc_btn: "Снять ассоциации",
      minimize_to_tray: "Сворачивать в трей при закрытии",
      minimize_to_tray_sub: "При нажатии на крестик клиент продолжает работу в области уведомлений",
      autostart_win: "Запускать при входе в Windows",
      autostart_sub: "Автоматический старт клиента после загрузки системы",
      open_data_dir: "Открыть папку данных",
      about_desc: "BitTorrent-клиент для Windows на базе librqbit.",
      about_info_title: "Сведения",
      about_engine_lbl: "Движок",
      about_ui_lbl: "Интерфейс",
      about_proto_lbl: "Протоколы",
      about_platform_lbl: "Платформа",
      about_keys_title: "Горячие клавиши",
      ak_add_torrent: "Добавить .torrent",
      ak_add_magnet: "Добавить Magnet / URL",
      ak_paste: "Вставить из буфера",
      ak_search: "Поиск / фильтр",
      ak_toggle: "Пауза / возобновить",
      ak_nav: "Навигация по списку",
      ak_delete: "Удалить выбранные",
      ak_scale: "Масштаб интерфейса",
    },
    en: {
      menu_file: "File",
      menu_add_torrent: "Add .torrent file...",
      menu_add_magnet: "Add Magnet / URL...",
      menu_quit: "Exit",
      menu_transfers: "Transfers",
      menu_view: "View",
      menu_tools: "Tools",
      menu_help: "Help",
      add_torrent: "Add",
      add_torrent_tip: "Add .torrent file (Ctrl+O)",
      add_magnet_tip: "Add Magnet link or URL (Ctrl+M)",
      resume_sel: "Resume",
      pause_sel: "Pause",
      open_folder: "Open folder",
      delete_sel: "Delete",
      search_placeholder: "Filter...",
      clear_search: "Clear filter",
      status_starting: "Starting...",
      player_title: "Playback",
      view_cards: "Cards",
      view_table: "Table",
      create_torrent: "Create .torrent...",
      settings: "Settings...",
      resume_all: "Resume all",
      pause_all: "Pause all",
      toggle_sidebar: "Sidebar",
      toggle_drawer_lbl: "Details panel",
      about: "About",
      cb_detected: "Magnet link in clipboard:",
      add_now: "Add",
      dismiss: "Dismiss",
      section_transfers: "Status",
      section_categories: "Categories",
      add_category: "New category",
      cat_name_ph: "Name...",
      empty_title: "No transfers",
      empty_desc: "Drop a .torrent file here or add one from the toolbar above.",
      open_torrent: "Add .torrent",
      paste_magnet: "Paste Magnet",
      paste_btn: "Paste",
      no_match: "No matching torrents",
      reset_filters: "Reset filter",
      tab_general: "General",
      tab_files: "Files",
      tab_peers: "Peers",
      tab_trackers: "Trackers",
      tab_graph: "Speed",
      tab_logs: "Log",
      toggle_drawer: "Collapse / expand",
      download: "Download",
      upload: "Upload",
      peak: "Scale",
      copy_logs: "Copy",
      clear_logs: "Clear",
      speed_limit: "Limit",
      dl_limit_title: "Download speed limit",
      unlimited: "Unlimited",
      alt_speed_on: "Alternative speed limits",
      alt_speed_off: "Disable alternative limits",
      dnd_drop_title: "Drop .torrent file to add",
      modal_add_torrent: "Add torrent",
      modal_add_magnet: "Add from link",
      save_path: "Save path",
      browse: "Browse...",
      category: "Category",
      create_subfolder: "Create folder named after torrent",
      create_subfolder_def: "Create subfolder named after torrent",
      create_subfolder_sub: "Choosing C:\\ automatically creates C:\\TorrentName",
      add_paused: "Add paused",
      overwrite_files: "Overwrite existing files",
      select_all: "All",
      select_none: "None",
      filter_files: "Filter...",
      cancel: "Cancel",
      close: "Close",
      add: "Add",
      save: "Save",
      delete: "Delete",
      start_download: "Download",
      magnet_label: "Magnet links, URLs, or Info-Hashes (one per line)",
      modal_delete: "Remove torrent",
      delete_files_disk: "Also delete downloaded files from disk",
      source_path: "Source file or folder",
      file: "File...",
      folder: "Folder...",
      save_as: "Save as",
      trackers_label: "Trackers (one per line)",
      piece_size: "Piece size",
      auto_opt: "Auto",
      comment: "Comment",
      private_torrent: "Private torrent",
      seed_after: "Start seeding after creation",
      abort: "Abort",
      create_btn: "Create",
      player_hint: "Streaming over HTTP Range. For AVI/MKV/AC3 copy the URL to VLC or MPV.",
      copy_vlc: "Copy URL for VLC",
      open_external: "Open in browser",
      settings_title: "Settings",
      stab_downloads: "Downloads",
      stab_connection: "Connection",
      stab_speed: "Speed",
      stab_appearance: "Interface",
      stab_system: "System",
      default_dl_dir: "Default download folder",
      auto_trackers: "Append public trackers",
      auto_trackers_sub: "Adds open trackers to new torrents automatically",
      start_paused_def: "Add torrents paused",
      start_paused_sub: "Do not start downloading automatically",
      overwrite_def: "Overwrite existing files",
      overwrite_sub: "Allow verifying and resuming over existing files",
      confirm_del: "Confirm deletion",
      confirm_del_sub: "Show confirmation dialog before removing torrents",
      port_range: "Incoming port range",
      random_port: "Random",
      dht_sub: "Distributed hash table for trackerless peer discovery",
      upnp_sub: "Automatic router port forwarding",
      utp_sub: "UDP transport protocol",
      lsd_sub: "Local network peer discovery",
      ipv4_only: "IPv4 only",
      ipv4_sub: "Disable IPv6 connections",
      global_limits: "Normal limits (0 = unlimited)",
      dl_limit_kib: "Download (KB/s)",
      ul_limit_kib: "Upload (KB/s)",
      alt_limits: "Alternative limits",
      alt_dl_kib: "Download (KB/s)",
      alt_ul_kib: "Upload (KB/s)",
      theme_label: "Theme",
      theme_dark: "Dark",
      theme_contrast: "High Contrast",
      theme_slate: "Slate",
      theme_light: "Light",
      language: "Language",
      view_mode_lbl: "List view",
      marquee_mode_lbl: "Marquee scrolling for long names",
      marquee_hover: "On hover & selection",
      marquee_always: "Always",
      marquee_off: "Off",
      ui_scale_lbl: "Interface scale",
      sort_by: "Sort by",
      sort_dir: "Sort direction",
      col_name: "Name",
      col_size: "Size",
      col_progress: "Progress",
      col_state: "Status",
      col_seeds: "Seeds",
      col_peers: "Peers",
      col_dl: "Down speed",
      col_ul: "Up speed",
      col_eta: "ETA",
      col_ratio: "Ratio",
      graph_scope_all: "Global",
      graph_scope_sel: "Selected",
      log_lvl_all: "All",
      log_lvl_warn: "Warnings",
      log_lvl_err: "Errors",
      log_search_ph: "Filter logs...",
      ul_limit_title: "Upload speed limit",
      sort_name: "By name",
      sort_size_desc: "Size ↓",
      sort_size_asc: "Size ↑",
      clear_btn: "Clear",
      cat_modal_add: "New category",
      cat_name_lbl: "Name",
      cat_dir_lbl: "Default save folder (optional)",
      cat_dir_ph: "Use default download folder",
      cat_del_title: "Delete category",
      cb_watch: "Watch clipboard for Magnet links",
      cb_watch_sub: "Offer to add when a magnet link is copied",
      win_assoc_title: "magnet: & .torrent associations",
      win_assoc_desc: "Registered under current user (HKCU), no administrator rights needed.",
      win_assoc_btn: "Register associations",
      win_unassoc_btn: "Unregister",
      minimize_to_tray: "Minimize to system tray on close",
      minimize_to_tray_sub: "Keep MqTorrent running in the notification area when closing the window",
      autostart_win: "Launch at Windows sign-in",
      autostart_sub: "Start MqTorrent automatically with Windows",
      open_data_dir: "Open data folder",
      about_desc: "BitTorrent client for Windows powered by librqbit.",
      about_info_title: "Information",
      about_engine_lbl: "Engine",
      about_ui_lbl: "Interface",
      about_proto_lbl: "Protocols",
      about_platform_lbl: "Platform",
      about_keys_title: "Keyboard shortcuts",
      ak_add_torrent: "Add .torrent",
      ak_add_magnet: "Add Magnet / URL",
      ak_paste: "Paste from clipboard",
      ak_search: "Search / filter",
      ak_toggle: "Pause / resume",
      ak_nav: "Navigate list",
      ak_delete: "Delete selected",
      ak_scale: "Interface scale",
    },
  };

  const DEFAULT_CATEGORY_EN = {
    "Видео": "Video",
    "Игры": "Games",
    "Программы": "Software",
    "Музыка": "Music",
    "Документы": "Documents",
  };

  const INITIAL_DOC_LANG = document.documentElement.lang === "en" ? "en" : "ru";

  function lang() {
    return state.previewLang || (state.settings && state.settings.language) || INITIAL_DOC_LANG;
  }

  function t(ru, en) {
    return lang() === "en" ? en : ru;
  }

  function displayCategory(cat) {
    if (!cat) return "";
    return lang() === "en" ? (DEFAULT_CATEGORY_EN[cat] || cat) : cat;
  }

  function peerStateLabel(st) {
    const k = String(st || "").toLowerCase();
    const map = lang() === "en"
      ? { live: "Live", connecting: "Connecting", queued: "Queued", dead: "Dead", not_needed: "Not needed" }
      : { live: "Активен", connecting: "Подключение", queued: "В очереди", dead: "Отключён", not_needed: "Не нужен" };
    return map[k] || st;
  }

  function applyStaticI18n() {
    const curLang = lang();
    document.documentElement.lang = curLang;
    const dict = I18N[curLang] || I18N.ru;
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (dict[k]) el.textContent = dict[k];
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const k = el.getAttribute("data-i18n-placeholder");
      if (dict[k]) el.setAttribute("placeholder", dict[k]);
    });
    document.querySelectorAll("[data-tip]").forEach((el) => {
      const k = el.getAttribute("data-tip");
      if (dict[k]) el.setAttribute("title", dict[k]);
    });
    document.querySelectorAll("[data-i18n-aria]").forEach((el) => {
      const k = el.getAttribute("data-i18n-aria");
      if (dict[k]) el.setAttribute("aria-label", dict[k]);
    });
    const ml = document.getElementById("menuLangLabel");
    if (ml) ml.textContent = curLang === "ru" ? "Язык: English" : "Language: Русский";
    const isEn = curLang === "en";
    document.querySelectorAll("#speedLimitPopup [data-limit-dl], #speedLimitPopup [data-limit-ul]").forEach((btn) => {
      const kb = Number(btn.getAttribute("data-limit-dl") ?? btn.getAttribute("data-limit-ul"));
      const lbl = btn.querySelector(".limit-lbl");
      if (kb > 0 && lbl) {
        lbl.textContent = kb >= 1000
          ? `${kb / 1000} ${isEn ? "MB/s" : "МБ/с"}`
          : `${kb} ${isEn ? "KB/s" : "КБ/с"}`;
      }
    });
    const pieceSel = document.getElementById("ctPieceSize");
    if (pieceSel) {
      for (const opt of pieceSel.options) {
        const bytes = Number(opt.value);
        if (bytes > 0) {
          opt.textContent = bytes >= 1048576
            ? `${bytes / 1048576} ${isEn ? "MB" : "МБ"}`
            : `${bytes / 1024} ${isEn ? "KB" : "КБ"}`;
        }
      }
    }
    if (!state.snapshot) {
      const zeroB = isEn ? "0 B" : "0 Б";
      const zeroS = isEn ? "0 B/s" : "0 Б/с";
      const setInit = (id, v) => { const el = document.getElementById(id); if (el) el.textContent = v; };
      setInit("sbPortText", `${isEn ? "Port" : "Порт"}: —`);
      setInit("sbPeers", `${isEn ? "Peers" : "Пиры"}: 0`);
      setInit("sbSessDl", zeroB);
      setInit("sbSessUl", zeroB);
      setInit("stDlSpeed", zeroS);
      setInit("stUlSpeed", zeroS);
      setInit("stDlTotal", `(${zeroB})`);
      setInit("stUlTotal", `(${zeroB})`);
      setInit("grCurDl", zeroS);
      setInit("grCurUl", zeroS);
    }
    document.querySelectorAll("select").forEach(syncCustomSelect);
    updateCtPrivateHint();
    updateSpeedLimitHints();
    updateSettingsSubfolderHint();
  }

  // =========================================================================
  // Formatting & Persistence Helpers
  // =========================================================================
  const UI_PREF_KEY = "mqtorrent_ui_prefs_v1";

  function loadUiPrefs() {
    try {
      const raw = localStorage.getItem(UI_PREF_KEY);
      return raw ? JSON.parse(raw) : {};
    } catch (_) {
      return {};
    }
  }

  let uiPrefsSaveTimer = null;
  function saveUiPrefs() {
    const sbEl = document.getElementById("sidebar");
    const drEl = document.getElementById("detailsDrawer");
    const sbW = sbEl && sbEl.style.width ? parseInt(sbEl.style.width, 10) : null;
    const drH = drEl && drEl.style.height ? parseInt(drEl.style.height, 10) : null;
    const payload = {
      sortCol: state.sortCol,
      sortAsc: state.sortAsc,
      drawerExpanded: state.drawerExpanded,
      drawerTab: state.drawerTab,
      sidebarWidth: Number.isFinite(sbW) ? sbW : null,
      drawerHeight: Number.isFinite(drH) ? drH : null,
      hiddenCols: Array.from(state.hiddenCols),
    };
    try {
      localStorage.setItem(UI_PREF_KEY, JSON.stringify(payload));
    } catch (_) {}
    if (uiPrefsSaveTimer) clearTimeout(uiPrefsSaveTimer);
    uiPrefsSaveTimer = setTimeout(() => {
      uiPrefsSaveTimer = null;
      apiPost("/api/ui-prefs", {
        sort_col: payload.sortCol,
        sort_asc: payload.sortAsc,
        drawer_expanded: payload.drawerExpanded,
        drawer_tab: payload.drawerTab,
        sidebar_width: payload.sidebarWidth,
        drawer_height: payload.drawerHeight,
        hidden_cols: payload.hiddenCols,
      }).catch(() => {});
    }, 180);
  }

  function fmtBytes(bytes) {
    const b = Number(bytes || 0);
    const units = lang() === "en" ? ["B", "KB", "MB", "GB", "TB"] : ["Б", "КБ", "МБ", "ГБ", "ТБ"];
    if (b < 1000) return `${Math.round(b)} ${units[0]}`;
    let v = b, i = 0;
    while (v >= 1000 && i < units.length - 1) { v /= 1000; i++; }
    return `${v.toFixed(i === 1 ? 1 : 2)} ${units[i]}`;
  }

  function fmtSpeed(bps) {
    const v = Number(bps || 0);
    const units = lang() === "en" ? ["B/s", "KB/s", "MB/s", "GB/s"] : ["Б/с", "КБ/с", "МБ/с", "ГБ/с"];
    if (v <= 0.5) return `0 ${units[0]}`;
    let cur = v, i = 0;
    while (cur >= 1000 && i < units.length - 1) { cur /= 1000; i++; }
    return `${cur.toFixed(i >= 2 ? 2 : i === 1 ? 1 : 0)} ${units[i]}`;
  }

  function fmtEta(secs) {
    if (secs === null || secs === undefined) return "∞";
    const n = Number(secs);
    if (!Number.isFinite(n) || n < 0) return "∞";
    if (n === 0) return "—";
    if (n > 86400 * 99) return "∞";
    const d = Math.floor(n / 86400);
    const h = Math.floor((n % 86400) / 3600);
    const m = Math.floor((n % 3600) / 60);
    const s = Math.floor(n % 60);
    if (lang() === "en") {
      if (d > 0) return `${d}d ${h}h`;
      if (h > 0) return `${h}h ${m}m`;
      if (m > 0) return `${m}m ${s}s`;
      return `${s}s`;
    }
    if (d > 0) return `${d}д ${h}ч`;
    if (h > 0) return `${h}ч ${m}м`;
    if (m > 0) return `${m}м ${s}с`;
    return `${s}с`;
  }

  function statusLabel(st) {
    const map = lang() === "en"
      ? { initializing: "Checking", downloading: "Downloading", seeding: "Seeding", completed: "Completed", paused: "Paused", missing: "Missing files", error: "Error" }
      : { initializing: "Проверка", downloading: "Загрузка", seeding: "Раздача", completed: "Завершён", paused: "Пауза", missing: "Файл утерян", error: "Ошибка" };
    return map[st] || st;
  }

  function progressColorClass(st) {
    if (st === "completed") return "muted";
    if (st === "paused") return "amber";
    if (st === "error" || st === "missing") return "red";
    return "";
  }

  function escHtml(s) {
    return String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  // =========================================================================
  // Application State & Render Caches (Eliminates DOM Thrashing)
  // =========================================================================
  const savedPrefs = loadUiPrefs();

  const state = {
    snapshot: null,
    settings: null,
    cachedLogs: [],
    lastLogSeq: -1,
    cachedSpeedHistory: [],
    statusFilter: "all",
    categoryFilter: null,
    search: "",
    sortCol: savedPrefs.sortCol || "id",
    sortAsc: savedPrefs.sortAsc !== false,
    hiddenCols: new Set(Array.isArray(savedPrefs.hiddenCols) ? savedPrefs.hiddenCols.filter((c) => c !== "name") : []),
    appliedUiScale: null,
    selectedIds: new Set(),
    primarySelectedId: null,
    selectionAnchorId: null,
    lastFilteredList: [],
    drawerExpanded: !!savedPrefs.drawerExpanded,
    drawerTab: savedPrefs.drawerTab || "general",
    fileEditTorrentId: null,
    fileEditMap: new Map(),
    fileEditDirty: false,
    fileFilter: "",
    collapsedFolders: new Set(),
    addTorrentToken: null,
    addTorrentMeta: null,
    addTorrentSelected: new Map(),
    addTorrentSearch: "",
    addTorrentSort: "name",
    addTorrentCollapsed: new Set(),
    deleteTargets: [],
    editingCategoryOldName: null,
    deleteCategoryTarget: null,
    currentStreamUrl: "",
    dismissedMagnet: null,
    detectedMagnet: null,
    createPolling: null,
    createRunning: false,
    ctOutputAuto: true,
    ctSavedPublicTrackers: null,
    ctLastFinished: null,
    uiPrefsHydrated: false,
    settingsMutationSeq: 0,
    dialogOpen: false,
    activeModalId: null,
    lastFocusedBeforeModal: null,
    modalQueue: [],
    modalQueueTimer: null,
    scalePreviewTimer: null,
    hotkeyScaleTarget: null,
    hotkeyScaleTimer: null,
    lastTheme: null,
    previewThemePref: null,
    lastMarqueeMode: null,
    lastLang: null,
    previewLang: null,
    graphHoverX: null,
    graphScope: "all",
    torrentSpeedHistory: new Map(),
    lastTorrentHistMs: 0,
    atFolderManual: false,
    amFolderManual: false,
    peersSortCol: "downloaded",
    peersSortAsc: false,
    peersActiveOnly: false,
    logLevelFilter: "all",
    logSearch: "",
    openMenubarKey: null,
    activeMenuKbdIndex: -1,
    // Render diff caches
    sidebarStructKey: "",
    tableHeaderKey: "",
    tableRowMap: new Map(),
    cardRowMap: new Map(),
    generalStructKey: "",
    lastPieceMapKey: "",
    filesStructKey: "",
    peersFp: "",
    trackersFp: "",
    renderedLogSeq: -2,
  };

  function isTorrentStopped(st) {
    return st === "paused" || st === "completed" || st === "error" || st === "missing";
  }

  function parseNonNegInt(raw, fallback, max = 1000000) {
    const s = String(raw ?? "").trim();
    if (s === "") return fallback;
    const n = Number(s);
    if (!Number.isFinite(n)) return fallback;
    return Math.min(max, Math.max(0, Math.trunc(n)));
  }

  async function apiGet(url) {
    const res = await fetch(url, {
      cache: "no-store",
      headers: { "X-MqTorrent-Token": API_TOKEN },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  }

  async function apiPost(url, body = {}) {
    const res = await fetch(url, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-MqTorrent-Token": API_TOKEN,
      },
      body: JSON.stringify(body),
    });
    const text = await res.text();
    try {
      const data = text ? JSON.parse(text) : {};
      if (!res.ok && data && typeof data === "object" && !("ok" in data)) {
        data.ok = false;
        if (!data.error) data.error = `HTTP ${res.status}`;
      }
      return data;
    } catch (_) {
      return { ok: false, error: text.trim() || `HTTP ${res.status}` };
    }
  }

  function applyThemePref(pref) {
    document.documentElement.setAttribute("data-theme", pref || "midnight");
    redrawVisibleCanvases();
  }

  const COL_WEIGHTS = {
    id: 3.6, name: 19.4, size: 8.6, progress: 9.8, state: 10.4,
    seeds: 5.5, peers: 5.5, dl: 8.5, ul: 8.1, eta: 7.2, ratio: 6.4, cat: 7.0,
  };
  const ALL_COLS = Object.keys(COL_WEIGHTS);

  function applyHiddenColumns() {
    let styleEl = document.getElementById("colVisStyle");
    if (!styleEl) {
      styleEl = document.createElement("style");
      styleEl.id = "colVisStyle";
      document.head.appendChild(styleEl);
    }
    const hidden = state.hiddenCols;
    if (!hidden || hidden.size === 0) {
      styleEl.textContent = "";
      scheduleMarqueeRefresh();
      return;
    }
    const rules = [];
    let freed = 0;
    let visSum = 0;
    for (const c of ALL_COLS) {
      if (c !== "name" && hidden.has(c)) {
        rules.push(`.torrent-table [data-col="${c}"] { display: none !important; }`);
        freed += COL_WEIGHTS[c];
      } else {
        visSum += COL_WEIGHTS[c];
      }
    }
    // Give 55% of freed width to Name (most useful for long torrent titles) and distribute 45% proportionally.
    const nameBonus = freed * 0.55;
    const sharePool = freed * 0.45;
    for (const c of ALL_COLS) {
      if (c !== "name" && hidden.has(c)) continue;
      const base = COL_WEIGHTS[c];
      const w = base + (visSum > 0 ? (base / visSum) * sharePool : 0) + (c === "name" ? nameBonus : 0);
      rules.push(`.torrent-table [data-col="${c}"] { width: ${w.toFixed(2)}% !important; }`);
    }
    styleEl.textContent = rules.join("\n");
    scheduleMarqueeRefresh();
  }

  function toast(msg, kind = "", opts = {}) {
    const stack = document.getElementById("toastStack");
    let el = null;
    if (opts.id) {
      el = stack.querySelector(`[data-toast-id="${opts.id}"]`);
    }
    const dismiss = (target) => {
      if (!target || target._closing) return;
      target._closing = true;
      if (target._hideTimer) clearTimeout(target._hideTimer);
      if (target._removeTimer) clearTimeout(target._removeTimer);
      target.classList.add("closing");
      target._removeTimer = setTimeout(() => target.remove(), 160);
    };
    if (!el) {
      el = document.createElement("div");
      if (opts.id) el.setAttribute("data-toast-id", opts.id);
      el.innerHTML = `<span class="toast-msg"></span><button type="button" class="toast-close" aria-label="${escHtml(t("Закрыть", "Close"))}">${svgIcon("x")}</button>`;
      el.querySelector(".toast-close").onclick = () => dismiss(el);
      el.addEventListener("mouseenter", () => {
        if (el._hideTimer) {
          clearTimeout(el._hideTimer);
          el._hideTimer = null;
          el._remaining = Math.max(900, (el._remaining || 3200) - (Date.now() - (el._startedAt || Date.now())));
        }
      });
      el.addEventListener("mouseleave", () => {
        if (!el._closing && !el._hideTimer) {
          el._startedAt = Date.now();
          el._hideTimer = setTimeout(() => dismiss(el), Math.max(900, el._remaining || 1400));
        }
      });
      stack.appendChild(el);
    }
    if (el._hideTimer) clearTimeout(el._hideTimer);
    if (el._removeTimer) clearTimeout(el._removeTimer);
    el._closing = false;
    el.className = `toast ${kind}`;
    el.querySelector(".toast-msg").textContent = msg;
    const duration = opts.duration || (kind === "err" ? 5000 : 3400);
    el._remaining = duration;
    el._startedAt = Date.now();
    el._hideTimer = setTimeout(() => dismiss(el), duration);
  }

  async function copyText(text, successMsg) {
    try {
      if (!navigator.clipboard?.writeText) throw new Error("Clipboard unavailable");
      await navigator.clipboard.writeText(text);
      if (successMsg) toast(successMsg, "ok");
    } catch (_) {
      toast(t("Не удалось скопировать в буфер обмена", "Failed to copy to clipboard"), "err");
    }
  }

  // =========================================================================
  // Adaptive Polling (Minimal Idle CPU & Zero Redundant Payload)
  // =========================================================================
  let pollInFlight = false;
  let pollTimer = null;
  let pendingImmediatePoll = false;

  function computePollDelayMs() {
    if (document.hidden) return 3500;
    const torrents = state.snapshot?.torrents || [];
    const hasActive = torrents.some(
      (x) =>
        x.state === "downloading" ||
        x.state === "initializing" ||
        x.download_speed_bps > 1 ||
        x.upload_speed_bps > 1
    );
    if (hasActive) return 750;
    if (state.drawerExpanded && (state.drawerTab === "graph" || state.drawerTab === "peers")) {
      return 1100;
    }
    return 1800;
  }

  function scheduleNextPoll() {
    if (pollTimer) clearTimeout(pollTimer);
    pollTimer = setTimeout(() => pollState(false), computePollDelayMs());
  }

  async function pollState(immediate = false) {
    if (pollInFlight) {
      if (immediate) pendingImmediatePoll = true;
      return;
    }
    if (pollTimer) {
      clearTimeout(pollTimer);
      pollTimer = null;
    }
    pollInFlight = true;
    try {
      const selParam = state.primarySelectedId !== null ? state.primarySelectedId : -1;
      const wantPeers = state.drawerExpanded && state.drawerTab === "peers" && selParam >= 0 ? 1 : 0;
      const wantPieces = state.drawerExpanded && state.drawerTab === "general" && selParam >= 0 ? 1 : 0;
      const wantGraph = state.drawerExpanded && state.drawerTab === "graph" ? 1 : 0;
      const logSeqParam = state.lastLogSeq >= 0 ? `&log_seq=${state.lastLogSeq}` : "";

      const pollStartSeq = state.settingsMutationSeq;
      const data = await apiGet(
        `/api/state?selected=${selParam}&peers=${wantPeers}&pieces=${wantPieces}&graph=${wantGraph}${logSeqParam}`
      );
      const snap = data.snapshot;
      if (Array.isArray(snap.logs)) {
        state.cachedLogs = snap.logs;
        state.lastLogSeq = snap.log_seq ?? 0;
      }
      if (Array.isArray(snap.speed_history)) {
        state.cachedSpeedHistory = snap.speed_history;
      }
      snap.logs = state.cachedLogs;
      snap.speed_history = state.cachedSpeedHistory;

      state.snapshot = snap;
      if (snap.app_version) {
        const verEl = document.getElementById("aboutVersion");
        const verTxt = `v${snap.app_version}`;
        if (verEl && verEl.textContent !== verTxt) verEl.textContent = verTxt;
      }
      // Track lightweight per-torrent speed history at ~1 Hz so the Speed Graph
      // "Selected" X-axis (-3m .. now) stays aligned with the backend 1s global timeline.
      const nowHistMs = Date.now();
      const shouldPushHist = (nowHistMs - state.lastTorrentHistMs) >= 950;
      if (shouldPushHist) state.lastTorrentHistMs = nowHistMs;
      const liveIds = new Set();
      for (const tr of (snap.torrents || [])) {
        liveIds.add(tr.id);
        let arr = state.torrentSpeedHistory.get(tr.id);
        if (!arr) {
          arr = [[tr.download_speed_bps || 0, tr.upload_speed_bps || 0]];
          state.torrentSpeedHistory.set(tr.id, arr);
        } else if (shouldPushHist) {
          arr.push([tr.download_speed_bps || 0, tr.upload_speed_bps || 0]);
          if (arr.length > 180) arr.shift();
        }
      }
      for (const id of Array.from(state.torrentSpeedHistory.keys())) {
        if (!liveIds.has(id)) state.torrentSpeedHistory.delete(id);
      }

      // Do not overwrite locally-triggered quick settings changes (view_mode / sidebar / lang)
      // with a stale poll response that started before the mutation completed.
      if (state.settingsMutationSeq === pollStartSeq) {
        state.settings = data.settings;
      }

      if (!state.uiPrefsHydrated && state.settings) {
        state.uiPrefsHydrated = true;
        if (state.settings.ui_sort_col) state.sortCol = state.settings.ui_sort_col;
        if (typeof state.settings.ui_sort_asc === "boolean") state.sortAsc = state.settings.ui_sort_asc;
        if (typeof state.settings.ui_drawer_expanded === "boolean") state.drawerExpanded = state.settings.ui_drawer_expanded;
        if (state.settings.ui_drawer_tab) state.drawerTab = state.settings.ui_drawer_tab;
        if (Array.isArray(state.settings.ui_hidden_cols)) {
          state.hiddenCols = new Set(state.settings.ui_hidden_cols.filter((c) => c !== "name"));
          applyHiddenColumns();
        }
        const sbEl = document.getElementById("sidebar");
        const drEl = document.getElementById("detailsDrawer");
        if (sbEl && state.settings.ui_sidebar_width >= 170 && state.settings.ui_sidebar_width <= 320) {
          sbEl.style.width = `${state.settings.ui_sidebar_width}px`;
        }
        if (drEl && state.settings.ui_drawer_height >= 145 && state.settings.ui_drawer_height <= 520) {
          drEl.style.height = `${state.settings.ui_drawer_height}px`;
        }
      }

      // Only sync theme, marquee mode & UI scale from backend when Settings modal isn't previewing
      if (state.settings.theme !== state.lastTheme) {
        state.lastTheme = state.settings.theme;
        if (state.activeModalId !== "modalSettings") {
          applyThemePref(state.settings.theme);
        }
      }
      const nextMarquee = state.settings.marquee_mode || "hover";
      if (nextMarquee !== state.lastMarqueeMode) {
        state.lastMarqueeMode = nextMarquee;
        document.body.setAttribute("data-marquee", nextMarquee);
      }
      if (state.activeModalId !== "modalSettings" && state.hotkeyScaleTarget === null) {
        const nextScale = Number(state.settings.ui_scale || 100);
        if (state.appliedUiScale !== nextScale) {
          applyUiScale(nextScale);
        }
      }
      if (state.settings.language !== state.lastLang) {
        state.lastLang = state.settings.language;
        applyStaticI18n();
      }

      const sb = document.getElementById("sidebar");
      const sbRes = document.getElementById("sidebarResizer");
      const showSb = state.settings.show_sidebar !== false;
      sb.classList.toggle("collapsed", !showSb);
      sbRes.classList.toggle("hidden", !showSb);

      const isTable = state.settings.view_mode !== "cards";
      document.getElementById("btnViewTable").classList.toggle("active", isTable);
      document.getElementById("btnViewCards").classList.toggle("active", !isTable);

      const validIds = new Set((state.snapshot.torrents || []).map((x) => x.id));
      for (const id of Array.from(state.selectedIds)) {
        if (!validIds.has(id)) state.selectedIds.delete(id);
      }
      if (state.primarySelectedId !== null && !validIds.has(state.primarySelectedId)) {
        state.primarySelectedId = state.selectedIds.size ? Array.from(state.selectedIds)[0] : null;
      }
      if (state.selectionAnchorId !== null && !validIds.has(state.selectionAnchorId)) {
        state.selectionAnchorId = state.primarySelectedId;
      }

      if (Array.isArray(data.events) && data.events.length > 0) {
        for (const ev of data.events) {
          if (ev.kind === "toast") {
            toast(ev.message, ev.level || "");
          } else if (ev.kind === "open_torrent_preview" || ev.kind === "open_magnet") {
            enqueueModalEvent(ev);
          }
        }
      }

      if (!document.hidden || immediate) {
        renderAll();
      }
    } catch (_) {
    } finally {
      pollInFlight = false;
      if (pendingImmediatePoll) {
        pendingImmediatePoll = false;
        pollState(true);
      } else {
        scheduleNextPoll();
      }
    }
  }

  function enqueueModalEvent(ev) {
    if (!state.activeModalId) {
      openQueuedEvent(ev);
    } else {
      state.modalQueue.push(ev);
    }
  }

  function openQueuedEvent(ev) {
    if (ev.kind === "open_torrent_preview") openAddTorrentModal(ev.token, ev.meta);
    else if (ev.kind === "open_magnet") openAddMagnetModal(ev.uri);
  }

  async function pollClipboard() {
    if (document.hidden) return;
    if (!state.settings || !state.settings.clipboard_magnet_watch) {
      hideClipboardBanner();
      return;
    }
    try {
      const res = await apiGet("/api/clipboard-magnet");
      const mag = res.magnet;
      if (!mag || mag === state.dismissedMagnet) {
        hideClipboardBanner();
        return;
      }
      const hash = extractInfoHash(mag);
      if (hash && (state.snapshot?.torrents || []).some((x) => x.info_hash === hash)) {
        hideClipboardBanner();
        return;
      }
      state.detectedMagnet = mag;
      document.getElementById("cbPreview").textContent = extractMagnetName(mag);
      document.getElementById("clipboardBanner").classList.remove("hidden");
    } catch (_) {}
  }

  function hideClipboardBanner() {
    state.detectedMagnet = null;
    document.getElementById("clipboardBanner").classList.add("hidden");
  }

  function decodeBase32ToHex(b32) {
    const alphabet = "abcdefghijklmnopqrstuvwxyz234567";
    const s = b32.toLowerCase();
    if (s.length !== 32) return null;
    let bits = 0, bitLen = 0, hex = "";
    for (let i = 0; i < s.length; i++) {
      const v = alphabet.indexOf(s[i]);
      if (v < 0) return null;
      bits = (bits << 5) | v;
      bitLen += 5;
      if (bitLen >= 8) {
        bitLen -= 8;
        hex += ((bits >> bitLen) & 0xff).toString(16).padStart(2, "0");
      }
    }
    return hex.length === 40 ? hex : null;
  }

  function extractInfoHash(uri) {
    const lower = String(uri || "").trim().toLowerCase();
    if (/^[0-9a-f]{40}$/.test(lower)) return lower;
    if (/^[a-z2-7]{32}$/.test(lower)) return decodeBase32ToHex(lower);
    const mHex = lower.match(/urn:btih:([0-9a-f]{40})(?:&|$)/);
    if (mHex) return mHex[1];
    const mB32 = lower.match(/urn:btih:([a-z2-7]{32})(?:&|$)/);
    if (mB32) return decodeBase32ToHex(mB32[1]);
    return null;
  }

  function extractMagnetName(uri) {
    const m = String(uri || "").match(/[?&]dn=([^&]+)/i);
    if (m) {
      try { return decodeURIComponent(m[1].replace(/\+/g, " ")); } catch (_) {}
    }
    const h = extractInfoHash(uri);
    return h ? `btih:${h.slice(0, 16)}...` : "magnet link";
  }

  // =========================================================================
  // Filtering & Sorting
  // =========================================================================
  function getCategory(infoHash) {
    return state.settings?.torrent_meta?.[infoHash]?.category || "";
  }

  function getFilteredTorrents() {
    const all = state.snapshot?.torrents || [];
    const q = state.search.trim().toLowerCase();

    const filtered = all.filter((x) => {
      switch (state.statusFilter) {
        case "downloading": if (x.state !== "downloading" && x.state !== "initializing") return false; break;
        case "seeding": if (x.state !== "seeding") return false; break;
        case "completed": if (!x.finished) return false; break;
        case "paused": if (x.state !== "paused") return false; break;
        case "active": if (!(x.download_speed_bps > 1 || x.upload_speed_bps > 1)) return false; break;
        case "error": if (x.state !== "error" && x.state !== "missing") return false; break;
      }
      if (state.categoryFilter !== null) {
        const cat = getCategory(x.info_hash);
        if (state.categoryFilter === "" ? cat !== "" : cat !== state.categoryFilter) return false;
      }
      if (q && !x.name.toLowerCase().includes(q) && !x.info_hash.toLowerCase().includes(q)) return false;
      return true;
    });

    const dir = state.sortAsc ? 1 : -1;
    filtered.sort((a, b) => {
      let d = 0;
      switch (state.sortCol) {
        case "id": d = a.id - b.id; break;
        case "name": d = a.name.localeCompare(b.name); break;
        case "size": d = a.total_bytes - b.total_bytes; break;
        case "progress": d = a.progress - b.progress; break;
        case "state": d = a.state.localeCompare(b.state); break;
        case "seeds": d = a.peers_seeders - b.peers_seeders; break;
        case "peers": d = a.peers_live - b.peers_live; break;
        case "dl": d = a.download_speed_bps - b.download_speed_bps; break;
        case "ul": d = a.upload_speed_bps - b.upload_speed_bps; break;
        case "eta": d = (a.eta_secs ?? 9e15) - (b.eta_secs ?? 9e15); break;
        case "ratio": d = a.ratio - b.ratio; break;
        case "cat": d = displayCategory(getCategory(a.info_hash)).localeCompare(displayCategory(getCategory(b.info_hash))); break;
      }
      return d * dir;
    });
    return filtered;
  }

  function getSelectedTorrent() {
    if (state.primarySelectedId === null) return null;
    return (state.snapshot?.torrents || []).find((x) => x.id === state.primarySelectedId) || null;
  }

  function pruneSelectionToFiltered(filtered) {
    const visibleIds = new Set(filtered.map((x) => x.id));
    let changed = false;
    for (const id of Array.from(state.selectedIds)) {
      if (!visibleIds.has(id)) {
        state.selectedIds.delete(id);
        changed = true;
      }
    }
    if (state.primarySelectedId !== null && !visibleIds.has(state.primarySelectedId)) {
      state.primarySelectedId = state.selectedIds.size ? Array.from(state.selectedIds)[0] : null;
      state.fileEditTorrentId = null;
      state.fileEditDirty = false;
      changed = true;
    }
    if (state.selectionAnchorId !== null && !visibleIds.has(state.selectionAnchorId)) {
      state.selectionAnchorId = state.primarySelectedId;
    }
    return changed;
  }

  // =========================================================================
  // Master Render (Keyed / Diffed — Never Thrashing DOM!)
  // =========================================================================
  function renderAll() {
    if (!state.snapshot) return;
    const filtered = getFilteredTorrents();
    pruneSelectionToFiltered(filtered);
    renderToolbarSelection();
    renderSidebar();
    renderMainList(filtered);
    renderDrawer();
    renderStatusBar();
  }

  function renderToolbarSelection() {
    const cnt = state.selectedIds.size;
    const has = cnt > 0;
    const all = state.snapshot?.torrents || [];
    const selList = has ? all.filter((v) => state.selectedIds.has(v.id)) : [];
    const hasStopped = selList.some((v) => isTorrentStopped(v.state));
    const hasRunning = selList.some((v) => !isTorrentStopped(v.state));
    document.getElementById("btnResumeSel").disabled = !hasStopped;
    document.getElementById("btnPauseSel").disabled = !hasRunning;
    document.getElementById("btnFolderSel").disabled = !getSelectedTorrent();
    document.getElementById("btnDeleteSel").disabled = !has;
    const badge = document.getElementById("selCountBadge");
    if (cnt > 1) {
      badge.textContent = `${cnt}`;
      badge.classList.remove("hidden");
    } else {
      badge.classList.add("hidden");
    }
  }

  function renderActiveFilterChip(filteredCount, totalCount) {
    const chip = document.getElementById("activeFilterChip");
    const txt = document.getElementById("activeFilterText");
    if (!chip || !txt) return;
    const parts = [];
    if (state.statusFilter !== "all") {
      const stMap = {
        downloading: t("Загружаются", "Downloading"),
        seeding: t("Раздаются", "Seeding"),
        completed: t("Завершённые", "Completed"),
        paused: t("На паузе", "Paused"),
        active: t("Активные", "Active"),
        error: t("С ошибками", "Errored"),
      };
      parts.push(stMap[state.statusFilter] || state.statusFilter);
    }
    if (state.categoryFilter !== null) {
      parts.push(state.categoryFilter === "" ? t("Без категории", "Uncategorized") : displayCategory(state.categoryFilter));
    }
    if (state.search.trim()) {
      parts.push(`«${state.search.trim()}»`);
    }
    if (parts.length === 0) {
      chip.classList.add("hidden");
      return;
    }
    txt.textContent = `${filteredCount} / ${totalCount}`;
    chip.title = `${t("Активные фильтры", "Active filters")}: ${parts.join(" · ")} (${t("нажмите для сброса", "click to reset")})`;
    chip.classList.remove("hidden");
  }

  function openCategoryModal(oldName = null) {
    state.editingCategoryOldName = oldName;
    const titleEl = document.getElementById("modalCategoryTitle");
    const nameEl = document.getElementById("catModalName");
    const dirEl = document.getElementById("catModalDir");
    if (oldName) {
      titleEl.textContent = t("Изменить категорию", "Edit category");
      nameEl.value = oldName;
      dirEl.value = state.settings?.category_dirs?.[oldName] || "";
    } else {
      titleEl.textContent = t("Новая категория", "New category");
      nameEl.value = "";
      dirEl.value = "";
    }
    showModal("modalCategory");
    setTimeout(() => { nameEl.focus(); nameEl.select(); }, 25);
  }

  function openDeleteCategoryModal(name) {
    state.deleteCategoryTarget = name;
    const affected = (state.snapshot?.torrents || []).filter((x) => getCategory(x.info_hash) === name).length;
    document.getElementById("delCatPrompt").textContent = affected > 0
      ? t(
          `Удалить категорию? Торренты (${affected}) останутся без категории, файлы на диске не затрагиваются.`,
          `Delete this category? ${affected} torrent(s) will become uncategorized; files on disk are unaffected.`
        )
      : t("Удалить категорию?", "Delete this category?");
    document.getElementById("delCatTargetName").textContent = displayCategory(name);
    showModal("modalDeleteCat");
  }

  function renderSidebar() {
    const all = state.snapshot.torrents || [];
    const cats = state.settings?.categories || [];
    const catDirs = state.settings?.category_dirs || {};
    const catDirsSig = cats.map((c) => `${c}=${catDirs[c] || ""}`).join("\0");
    const structKey = `${lang()}|${catDirsSig}`;

    const sfList = document.getElementById("statusFilterList");
    const cfList = document.getElementById("categoryFilterList");

    if (state.sidebarStructKey !== structKey) {
      state.sidebarStructKey = structKey;

      const statusDefs = [
        ["all", "layers", t("Все", "All")],
        ["downloading", "arrow-down", t("Загружаются", "Downloading")],
        ["seeding", "arrow-up", t("Раздаются", "Seeding")],
        ["completed", "check-circle", t("Завершённые", "Completed")],
        ["paused", "pause", t("На паузе", "Paused")],
        ["active", "activity", t("Активные", "Active")],
        ["error", "alert", t("С ошибками", "Errored")],
      ];

      sfList.innerHTML = statusDefs
        .map(([id, ico, label]) => `<button class="nav-item" data-sf="${id}">
          ${svgIcon(ico)}
          <span class="nav-item-label">${label}</span>
          <span class="nav-cnt">0</span>
        </button>`)
        .join("");

      sfList.querySelectorAll("[data-sf]").forEach((btn) => {
        btn.onclick = () => {
          state.statusFilter = btn.getAttribute("data-sf");
          renderAll();
        };
      });

      let catHtml = `
        <button class="nav-item" data-cf="__all">
          ${svgIcon("tag")}
          <span class="nav-item-label">${t("Все", "All")}</span>
          <span class="nav-cnt">0</span>
        </button>
        <button class="nav-item" data-cf="">
          ${svgIcon("tag")}
          <span class="nav-item-label">${t("Без категории", "Uncategorized")}</span>
          <span class="nav-cnt">0</span>
        </button>`;

      for (const c of cats) {
        const label = displayCategory(c);
        const dir = catDirs[c] || "";
        const tip = dir ? `${label} — ${t("Папка", "Folder")}: ${dir}` : label;
        catHtml += `<div class="nav-item" role="button" tabindex="0" data-cf="${escHtml(c)}" title="${escHtml(tip)}">
          ${svgIcon("tag")}
          <span class="nav-item-label">${escHtml(label)}</span>
          ${dir ? `<i class="cat-dir-dot" title="${escHtml(dir)}"></i>` : ""}
          <span class="cat-item-actions">
            <button type="button" class="cat-action-btn" data-edit-cat="${escHtml(c)}" title="${t("Изменить", "Edit")}">${svgIcon("pencil")}</button>
            <button type="button" class="cat-action-btn del" data-del-cat="${escHtml(c)}" title="${t("Удалить", "Delete")}">${svgIcon("x")}</button>
          </span>
          <span class="nav-cnt">0</span>
        </div>`;
      }
      cfList.innerHTML = catHtml;

      cfList.querySelectorAll("[data-cf]").forEach((btn) => {
        btn.onclick = (e) => {
          const edit = e.target.closest("[data-edit-cat]");
          if (edit) {
            e.stopPropagation();
            openCategoryModal(edit.getAttribute("data-edit-cat"));
            return;
          }
          const del = e.target.closest("[data-del-cat]");
          if (del) {
            e.stopPropagation();
            openDeleteCategoryModal(del.getAttribute("data-del-cat"));
            return;
          }
          const val = btn.getAttribute("data-cf");
          state.categoryFilter = val === "__all" ? null : val;
          renderAll();
        };
        btn.onkeydown = (e) => {
          if (e.key === "Enter" || e.key === " ") {
            if (e.target.closest("button")) return;
            e.preventDefault();
            const val = btn.getAttribute("data-cf");
            state.categoryFilter = val === "__all" ? null : val;
            renderAll();
          }
        };
      });
    }

    // In-place counts & active states (zero DOM rebuilds)
    const counts = {
      all: all.length,
      downloading: 0,
      seeding: 0,
      completed: 0,
      paused: 0,
      active: 0,
      error: 0,
    };
    const catCounts = new Map();
    let uncatCnt = 0;

    for (const x of all) {
      if (x.state === "downloading" || x.state === "initializing") counts.downloading++;
      if (x.state === "seeding") counts.seeding++;
      if (x.finished) counts.completed++;
      if (x.state === "paused") counts.paused++;
      if (x.download_speed_bps > 1 || x.upload_speed_bps > 1) counts.active++;
      if (x.state === "error" || x.state === "missing") counts.error++;
      const c = getCategory(x.info_hash);
      if (!c) uncatCnt++;
      else catCounts.set(c, (catCounts.get(c) || 0) + 1);
    }

    sfList.querySelectorAll("[data-sf]").forEach((btn) => {
      const id = btn.getAttribute("data-sf");
      btn.classList.toggle("active", state.statusFilter === id);
      const cntEl = btn.querySelector(".nav-cnt");
      const val = String(counts[id] || 0);
      if (cntEl.textContent !== val) cntEl.textContent = val;
    });

    cfList.querySelectorAll("[data-cf]").forEach((btn) => {
      const raw = btn.getAttribute("data-cf");
      const isActive = raw === "__all" ? state.categoryFilter === null : state.categoryFilter === raw;
      btn.classList.toggle("active", isActive);
      const cntEl = btn.querySelector(".nav-cnt");
      const val = String(raw === "__all" ? all.length : raw === "" ? uncatCnt : catCounts.get(raw) || 0);
      if (cntEl.textContent !== val) cntEl.textContent = val;
    });

    const snap = state.snapshot;
    document.getElementById("sbSessDl").textContent = fmtBytes(snap.session_downloaded);
    document.getElementById("sbSessUl").textContent = fmtBytes(snap.session_uploaded);
    const driveLabel = snap.disk_label || "C:";
    document.getElementById("sbDiskLabel").textContent = driveLabel;
    const diskWidget = document.getElementById("sbDiskWidget");
    const diskFree = document.getElementById("sbDiskFree");
    const diskBar = document.getElementById("sbDiskBar");
    if (snap.disk_total_bytes > 0) {
      const freeStr = fmtBytes(snap.disk_free_bytes);
      const totalStr = fmtBytes(snap.disk_total_bytes);
      diskFree.textContent = `${freeStr} ${t("своб.", "free")}`;
      if (diskWidget) {
        diskWidget.title = `${t("Диск", "Disk")} ${driveLabel} — ${freeStr} ${t("свободно из", "free of")} ${totalStr}`;
      }
      const usedPct = Math.min(100, Math.max(0, ((snap.disk_total_bytes - snap.disk_free_bytes) / snap.disk_total_bytes) * 100));
      diskBar.style.width = `${usedPct.toFixed(1)}%`;
      diskBar.className = `disk-bar-fill ${usedPct > 92 ? "crit" : usedPct > 80 ? "warn" : ""}`;
    } else {
      diskFree.textContent = "—";
      if (diskWidget) diskWidget.title = `${t("Диск", "Disk")} ${driveLabel}`;
      diskBar.style.width = "0%";
      diskBar.className = "disk-bar-fill";
    }
  }

  function renderMainList(precomputedFiltered = null) {
    if (!state.snapshot) return;
    const all = state.snapshot.torrents || [];
    const filtered = precomputedFiltered || getFilteredTorrents();
    if (!precomputedFiltered && pruneSelectionToFiltered(filtered)) {
      renderToolbarSelection();
      renderDrawer();
    }
    state.lastFilteredList = filtered;

    const emptyEl = document.getElementById("emptyState");
    const filterEmptyEl = document.getElementById("filterEmptyState");
    const cardsEl = document.getElementById("cardsContainer");
    const tableEl = document.getElementById("tableContainer");
    const viewportEl = document.getElementById("transferViewport");
    const isTable = state.settings?.view_mode !== "cards";
    viewportEl.classList.toggle("cards-mode", !isTable);

    // Sync Cards view sorting bar & active filter chip
    const cardsSortWrap = document.getElementById("cardsSortWrap");
    if (cardsSortWrap) {
      cardsSortWrap.classList.toggle("hidden", isTable);
      if (!isTable) {
        const sortSel = document.getElementById("cardsSortSelect");
        const dirBtn = document.getElementById("btnCardsSortDir");
        if (sortSel) {
          const validOpt = Array.from(sortSel.options).some((o) => o.value === state.sortCol);
          const targetVal = validOpt ? state.sortCol : "name";
          if (sortSel.value !== targetVal) {
            sortSel.value = targetVal;
            syncCustomSelect(sortSel);
          }
        }
        if (dirBtn) dirBtn.textContent = state.sortAsc ? "▲" : "▼";
      }
    }
    renderActiveFilterChip(filtered.length, all.length);

    if (isTable) {
      cardsEl.classList.add("hidden");
      tableEl.classList.remove("hidden");
      renderTableHeader();
      renderTableRows(filtered);
    } else {
      tableEl.classList.add("hidden");
      cardsEl.classList.remove("hidden");
      renderCardsView(filtered);
    }

    if (all.length === 0) {
      emptyEl.classList.remove("hidden");
      filterEmptyEl.classList.add("hidden");
    } else if (filtered.length === 0) {
      emptyEl.classList.add("hidden");
      filterEmptyEl.classList.remove("hidden");
    } else {
      emptyEl.classList.add("hidden");
      filterEmptyEl.classList.add("hidden");
    }
  }

  function renderTableHeader() {
    const key = `${lang()}|${state.sortCol}|${state.sortAsc}`;
    if (state.tableHeaderKey === key) return;
    state.tableHeaderKey = key;

    const cols = [
      ["id", "#"],
      ["name", t("Название", "Name")],
      ["size", t("Размер", "Size")],
      ["progress", t("Прогресс", "Progress")],
      ["state", t("Статус", "Status")],
      ["seeds", t("Сиды", "Seeds")],
      ["peers", t("Пиры", "Peers")],
      ["dl", t("Загрузка", "Down")],
      ["ul", t("Отдача", "Up")],
      ["eta", t("Осталось", "ETA")],
      ["ratio", t("Рейтинг", "Ratio")],
      ["cat", t("Категория", "Category")],
    ];

    const hdr = document.getElementById("tableHeaderRow");
    hdr.innerHTML = cols
      .map(([k, lbl]) => {
        const sorted = state.sortCol === k;
        const arrow = sorted ? (state.sortAsc ? " ▲" : " ▼") : "";
        return `<th data-col="${k}" data-sort="${k}" class="${sorted ? "sorted" : ""}" title="${lbl}">${lbl}${arrow}</th>`;
      })
      .join("");

    hdr.querySelectorAll("[data-sort]").forEach((th) => {
      th.onclick = () => {
        const k = th.getAttribute("data-sort");
        if (state.sortCol === k) state.sortAsc = !state.sortAsc;
        else { state.sortCol = k; state.sortAsc = true; }
        saveUiPrefs();
        renderAll();
      };
    });
    hdr.oncontextmenu = (e) => {
      e.preventDefault();
      openColumnVisibilityMenu(e.clientX, e.clientY, cols);
    };
  }

  function openColumnVisibilityMenu(x, y, cols) {
    closeMenubar();
    closePopovers();
    const menu = document.getElementById("contextMenu");
    menu.innerHTML = `
      <div class="menu-title">${t("Отображаемые колонки", "Visible columns")}</div>
      <div class="menu-sep"></div>
      ${cols.map(([k, lbl]) => {
        const visible = k === "name" || !state.hiddenCols.has(k);
        return `<button type="button" class="menu-item ${visible ? "active" : ""}" data-col-vis="${k}" ${k === "name" ? "disabled" : ""}>
          <span>${escHtml(lbl)}</span>
          ${svgIcon("check", "menu-check")}
        </button>`;
      }).join("")}
      <div class="menu-sep"></div>
      <button type="button" class="menu-item" data-col-reset="1">
        <span>${t("Показать все колонки", "Show all columns")}</span>
      </button>`;
    menu.classList.remove("hidden");
    state.activeMenuKbdIndex = -1;
    const mw = menu.offsetWidth, mh = menu.offsetHeight;
    menu.style.left = `${Math.max(6, Math.min(x, window.innerWidth - mw - 8))}px`;
    menu.style.top = `${Math.max(6, Math.min(y, window.innerHeight - mh - 8))}px`;
    state.activeMenuKbdIndex = -1;

    menu.querySelectorAll("[data-col-vis]").forEach((btn) => {
      btn.onclick = (e) => {
        e.stopPropagation();
        const k = btn.getAttribute("data-col-vis");
        if (k === "name") return;
        if (state.hiddenCols.has(k)) state.hiddenCols.delete(k);
        else state.hiddenCols.add(k);
        btn.classList.toggle("active", !state.hiddenCols.has(k));
        applyHiddenColumns();
        saveUiPrefs();
      };
    });
    const resetBtn = menu.querySelector("[data-col-reset]");
    if (resetBtn) {
      resetBtn.onclick = () => {
        state.hiddenCols.clear();
        applyHiddenColumns();
        saveUiPrefs();
        closeContextMenu();
      };
    }
  }

  function mqHtml(colKey) {
    return `<span class="mq-track"><span class="mq-rail" data-r="${colKey}"><span class="mq-text" data-c="${colKey}"></span><span class="mq-dup" aria-hidden="true"></span></span></span>`;
  }

  function createTableRow(id) {
    const tr = document.createElement("tr");
    tr.setAttribute("data-tid", String(id));
    tr.innerHTML = `
      <td class="td-muted num" data-col="id" data-c="id"></td>
      <td class="td-name" data-col="name">${mqHtml("name")}</td>
      <td class="num" data-col="size">${mqHtml("size")}</td>
      <td data-col="progress">
        <div class="td-prog-cell">
          <span class="num" data-c="pct"></span>
          <div class="progress-track"><div class="progress-fill" data-c="pfill"></div></div>
        </div>
      </td>
      <td data-col="state"><span class="st-label"><i class="st-dot" data-c="sdot"></i>${mqHtml("stxt")}</span></td>
      <td class="num" data-col="seeds" data-c="seeds"></td>
      <td class="num" data-col="peers" data-c="peers"></td>
      <td class="num" data-col="dl">${mqHtml("dl")}</td>
      <td class="num" data-col="ul">${mqHtml("ul")}</td>
      <td class="td-muted num" data-col="eta">${mqHtml("eta")}</td>
      <td class="num" data-col="ratio" data-c="ratio"></td>
      <td class="td-muted" data-col="cat">${mqHtml("cat")}</td>`;

    tr._refs = {
      id: tr.querySelector('[data-c="id"]'),
      name: tr.querySelector('[data-c="name"]'),
      size: tr.querySelector('[data-c="size"]'),
      pfill: tr.querySelector('[data-c="pfill"]'),
      pct: tr.querySelector('[data-c="pct"]'),
      sdot: tr.querySelector('[data-c="sdot"]'),
      stxt: tr.querySelector('[data-c="stxt"]'),
      seeds: tr.querySelector('[data-c="seeds"]'),
      peers: tr.querySelector('[data-c="peers"]'),
      dl: tr.querySelector('[data-c="dl"]'),
      dlRail: tr.querySelector('[data-r="dl"]'),
      ul: tr.querySelector('[data-c="ul"]'),
      ulRail: tr.querySelector('[data-r="ul"]'),
      eta: tr.querySelector('[data-c="eta"]'),
      ratio: tr.querySelector('[data-c="ratio"]'),
      cat: tr.querySelector('[data-c="cat"]'),
    };
    tr._fp = "";

    tr.onclick = (e) => handleRowSelect(id, e.ctrlKey || e.metaKey, e.shiftKey, state.lastFilteredList);
    tr.ondblclick = () => openTorrentFolder(id);
    tr.oncontextmenu = (e) => {
      e.preventDefault();
      if (!state.selectedIds.has(id)) handleRowSelect(id, false, false, state.lastFilteredList, false);
      openContextMenu(e.clientX, e.clientY, id);
    };
    return tr;
  }

  let marqueeRafId = 0;
  function refreshMarqueesNow() {
    marqueeRafId = 0;
    const isTable = state.settings?.view_mode !== "cards";
    const root = document.getElementById(isTable ? "tableBody" : "cardsContainer");
    if (!root || root.classList.contains("hidden")) return;
    const tracks = root.querySelectorAll(".mq-track");
    if (!tracks.length) return;
    const scaleF = (state.appliedUiScale || state.settings?.ui_scale || 100) / 100;
    const gapPx = Math.round(28 * scaleF);
    // Batch all layout reads first, then DOM writes, to avoid layout thrashing.
    const updates = [];
    for (let i = 0; i < tracks.length; i++) {
      const track = tracks[i];
      const rail = track.firstElementChild;
      if (!rail) continue;
      const text = rail.children[0];
      const dup = rail.children[1];
      if (!text || !dup) continue;
      const trackW = track.getBoundingClientRect().width;
      if (trackW <= 0) continue;
      const textW = text.getBoundingClientRect().width;
      const overflow = textW - trackW;
      updates.push([track, text, dup, textW, overflow]);
    }
    for (let i = 0; i < updates.length; i++) {
      const [track, text, dup, textW, overflow] = updates[i];
      if (overflow > 0.5) {
        const txt = text.textContent || "";
        if (dup.textContent !== txt) dup.textContent = txt;
        const loopDist = Math.ceil(textW + gapPx);
        const prevLoop = track._mqLoop || 0;
        if (!track.classList.contains("is-marquee") || Math.abs(loopDist - prevLoop) > 3) {
          track._mqLoop = loopDist;
          const dur = Math.max(3.6, Math.min(28, loopDist / 34));
          track.style.setProperty("--mq-gap", `${gapPx}px`);
          track.style.setProperty("--mq-loop", `-${loopDist}px`);
          track.style.setProperty("--mq-dur", `${dur.toFixed(2)}s`);
          track.classList.add("is-marquee");
        }
      } else if (track._mqLoop || track.classList.contains("is-marquee")) {
        track._mqLoop = 0;
        track.classList.remove("is-marquee");
        track.style.removeProperty("--mq-gap");
        track.style.removeProperty("--mq-loop");
        track.style.removeProperty("--mq-dur");
        if (dup.textContent) dup.textContent = "";
      }
    }
  }

  function scheduleMarqueeRefresh() {
    if (!marqueeRafId) {
      marqueeRafId = requestAnimationFrame(refreshMarqueesNow);
    }
  }

  function renderTableRows(list) {
    const body = document.getElementById("tableBody");
    const keepIds = new Set(list.map((x) => x.id));

    for (const [id, tr] of state.tableRowMap.entries()) {
      if (!keepIds.has(id)) {
        tr.remove();
        state.tableRowMap.delete(id);
      }
    }

    const curLang = lang();
    for (let idx = 0; idx < list.length; idx++) {
      const x = list[idx];
      let tr = state.tableRowMap.get(x.id);
      if (!tr) {
        tr = createTableRow(x.id);
        state.tableRowMap.set(x.id, tr);
      }

      const sel = state.selectedIds.has(x.id);
      const clampedProg = Math.min(1, Math.max(0, Number(x.progress || 0)));
      const pct = (clampedProg * 100).toFixed(1);
      const cat = getCategory(x.info_hash);
      const errTip = x.error_message || "";
      const fp = `${curLang}|${sel ? 1 : 0}|${x.name}|${x.total_bytes}|${pct}|${x.state}|${errTip}|${x.peers_seeders}|${x.peers_live}/${x.peers_seen}|${Math.round(x.download_speed_bps)}|${Math.round(x.upload_speed_bps)}|${x.eta_secs}|${(x.ratio || 0).toFixed(2)}|${cat}`;

      if (tr._fp !== fp) {
        tr._fp = fp;
        const r = tr._refs;
        tr.className = `st-${x.state}${sel ? " selected" : ""}`;
        r.id.textContent = String(x.id + 1);
        r.name.textContent = x.name;
        r.name.title = x.name;
        r.size.textContent = x.total_bytes > 0 ? fmtBytes(x.total_bytes) : "—";
        r.pfill.className = `progress-fill ${progressColorClass(x.state)}`;
        r.pfill.style.width = `${pct}%`;
        r.pct.textContent = `${pct}%`;
        r.sdot.className = `st-dot ${x.state}`;
        const stLbl = statusLabel(x.state);
        r.stxt.textContent = stLbl;
        r.sdot.parentElement.title = errTip || stLbl;
        r.seeds.className = `num ${x.peers_seeders > 0 ? "td-ul" : "td-muted"}`;
        r.seeds.textContent = String(x.peers_seeders || 0);
        r.peers.textContent = String(x.peers_live || 0);
        r.peers.title = x.peers_seen > 0 ? `${x.peers_live} (${x.peers_seen})` : String(x.peers_live || 0);
        r.dlRail.className = `mq-rail ${x.download_speed_bps > 1 ? "td-dl" : "td-muted"}`;
        r.dl.textContent = fmtSpeed(x.download_speed_bps);
        r.ulRail.className = `mq-rail ${x.upload_speed_bps > 1 ? "td-ul" : "td-muted"}`;
        r.ul.textContent = fmtSpeed(x.upload_speed_bps);
        r.eta.textContent = fmtEta(x.eta_secs);
        r.ratio.className = `num ${x.ratio >= 1 ? "td-ul" : "td-muted"}`;
        r.ratio.textContent = (x.ratio || 0).toFixed(2);
        const catLabel = displayCategory(cat);
        r.cat.textContent = catLabel || "—";
        r.cat.title = catLabel || "";
      }

      const expectedNode = body.children[idx];
      if (expectedNode !== tr) {
        body.insertBefore(tr, expectedNode || null);
      }
    }
    scheduleMarqueeRefresh();
  }

  function createCardNode(id) {
    const card = document.createElement("div");
    card.setAttribute("data-tid", String(id));
    card.className = "t-card";
    card.innerHTML = `
      <div class="t-card-top">
        <span class="st-label"><i class="st-dot" data-c="sdot"></i><span data-c="stxt"></span></span>
        <span class="cat-tag hidden" data-c="cat"></span>
        <div class="t-card-title">${mqHtml("name")}</div>
        <div class="t-card-actions">
          <button class="mini-icon-btn" data-act="toggle" data-c="btnToggle"></button>
          <button class="mini-icon-btn hidden" data-act="stream" data-c="btnStream">${svgIcon("play-circle")}</button>
          <button class="mini-icon-btn" data-act="folder" data-c="btnFolder">${svgIcon("folder-open")}</button>
          <button class="mini-icon-btn" data-act="delete" data-c="btnDelete">${svgIcon("trash-2")}</button>
        </div>
      </div>
      <div class="t-card-prog">
        <div class="progress-track"><div class="progress-fill" data-c="pfill"></div></div>
        <span class="t-card-pct num" data-c="pct"></span>
      </div>
      <div class="t-card-meta num">
        <span class="meta-chip" data-c="size"></span>
        <span class="meta-chip" data-c="dl">${svgIcon("arrow-down")}<span data-c="dlTxt"></span></span>
        <span class="meta-chip" data-c="ul">${svgIcon("arrow-up")}<span data-c="ulTxt"></span></span>
        <span class="meta-chip">${svgIcon("clock")}<span data-c="eta"></span></span>
        <span class="meta-chip">${svgIcon("users")}<span data-c="peers"></span></span>
        <span class="meta-chip" data-c="ratio"></span>
      </div>`;

    card._refs = {
      sdot: card.querySelector('[data-c="sdot"]'),
      stxt: card.querySelector('[data-c="stxt"]'),
      cat: card.querySelector('[data-c="cat"]'),
      name: card.querySelector('[data-c="name"]'),
      btnToggle: card.querySelector('[data-c="btnToggle"]'),
      btnStream: card.querySelector('[data-c="btnStream"]'),
      btnFolder: card.querySelector('[data-c="btnFolder"]'),
      btnDelete: card.querySelector('[data-c="btnDelete"]'),
      pfill: card.querySelector('[data-c="pfill"]'),
      pct: card.querySelector('[data-c="pct"]'),
      size: card.querySelector('[data-c="size"]'),
      dl: card.querySelector('[data-c="dl"]'),
      dlTxt: card.querySelector('[data-c="dlTxt"]'),
      ul: card.querySelector('[data-c="ul"]'),
      ulTxt: card.querySelector('[data-c="ulTxt"]'),
      eta: card.querySelector('[data-c="eta"]'),
      peers: card.querySelector('[data-c="peers"]'),
      ratio: card.querySelector('[data-c="ratio"]'),
    };
    card._fp = "";

    card.onclick = (e) => {
      const actBtn = e.target.closest("[data-act]");
      if (actBtn) {
        e.stopPropagation();
        const act = actBtn.getAttribute("data-act");
        if (act === "toggle") {
          const item = (state.snapshot?.torrents || []).find((v) => v.id === id);
          if (item) {
            const isPaused = isTorrentStopped(item.state);
            handleQuickAction(isPaused ? "resume" : "pause", id);
          }
        } else {
          handleQuickAction(act, id);
        }
        return;
      }
      handleRowSelect(id, e.ctrlKey || e.metaKey, e.shiftKey, state.lastFilteredList);
    };
    card.ondblclick = (e) => {
      if (e.target.closest("[data-act]")) return;
      openTorrentFolder(id);
    };
    card.oncontextmenu = (e) => {
      e.preventDefault();
      if (!state.selectedIds.has(id)) handleRowSelect(id, false, false, state.lastFilteredList, false);
      openContextMenu(e.clientX, e.clientY, id);
    };
    return card;
  }

  function renderCardsView(list) {
    const container = document.getElementById("cardsContainer");
    const keepIds = new Set(list.map((x) => x.id));

    for (const [id, card] of state.cardRowMap.entries()) {
      if (!keepIds.has(id)) {
        card.remove();
        state.cardRowMap.delete(id);
      }
    }

    const curLang = lang();
    for (let idx = 0; idx < list.length; idx++) {
      const x = list[idx];
      let card = state.cardRowMap.get(x.id);
      if (!card) {
        card = createCardNode(x.id);
        state.cardRowMap.set(x.id, card);
      }

      const sel = state.selectedIds.has(x.id);
      const clampedProg = Math.min(1, Math.max(0, Number(x.progress || 0)));
      const pct = (clampedProg * 100).toFixed(1);
      const cat = getCategory(x.info_hash);
      const hasMedia = !!x.primary_media_file;
      const errTip = x.error_message || "";
      const fp = `${curLang}|${sel ? 1 : 0}|${x.name}|${x.downloaded_bytes}/${x.total_bytes}|${pct}|${x.state}|${errTip}|${x.peers_live}/${x.peers_seeders}|${Math.round(x.download_speed_bps)}|${Math.round(x.upload_speed_bps)}|${x.eta_secs}|${(x.ratio || 0).toFixed(2)}|${cat}|${hasMedia ? 1 : 0}`;

      if (card._fp !== fp) {
        card._fp = fp;
        const r = card._refs;
        const isPaused = isTorrentStopped(x.state);
        card.className = `t-card st-${x.state}${sel ? " selected" : ""}`;
        r.sdot.className = `st-dot ${x.state}`;
        const stLbl = statusLabel(x.state);
        r.stxt.textContent = stLbl;
        r.sdot.parentElement.title = errTip || stLbl;
        if (cat) {
          const catLabel = displayCategory(cat);
          r.cat.textContent = catLabel;
          r.cat.title = catLabel;
          r.cat.classList.remove("hidden");
        } else {
          r.cat.title = "";
          r.cat.classList.add("hidden");
        }
        r.name.textContent = x.name;
        r.name.title = x.name;
        r.btnToggle.innerHTML = svgIcon(isPaused ? "play" : "pause");
        r.btnToggle.title = isPaused ? t("Возобновить", "Resume") : t("Пауза", "Pause");
        r.btnStream.classList.toggle("hidden", !hasMedia);
        r.btnStream.title = t("Смотреть", "Stream");
        r.btnFolder.title = t("Открыть папку", "Open folder");
        r.btnDelete.title = t("Удалить", "Delete");
        r.pfill.className = `progress-fill ${progressColorClass(x.state)}`;
        r.pfill.style.width = `${pct}%`;
        r.pct.textContent = `${pct}%`;
        r.size.textContent = x.total_bytes > 0
          ? `${fmtBytes(x.downloaded_bytes)} / ${fmtBytes(x.total_bytes)}`
          : t("Получение метаданных...", "Fetching metadata...");
        r.dl.className = `meta-chip ${x.download_speed_bps > 1 ? "dl" : ""}`;
        r.dlTxt.textContent = fmtSpeed(x.download_speed_bps);
        r.ul.className = `meta-chip ${x.upload_speed_bps > 1 ? "ul" : ""}`;
        r.ulTxt.textContent = fmtSpeed(x.upload_speed_bps);
        r.eta.textContent = fmtEta(x.eta_secs);
        r.peers.textContent = `${x.peers_live} (${x.peers_seeders})`;
        r.ratio.textContent = `${t("Рейтинг", "Ratio")}: ${(x.ratio || 0).toFixed(2)}`;
      }

      const expectedNode = container.children[idx];
      if (expectedNode !== card) {
        container.insertBefore(card, expectedNode || null);
      }
    }
    scheduleMarqueeRefresh();
  }

  function blurFocusedButton() {
    const ae = document.activeElement;
    if (ae && ae.tagName === "BUTTON") ae.blur();
  }

  async function openTorrentFolder(id) {
    const res = await apiPost("/api/torrents/action", { action: "open_folder", id });
    if (res && !res.ok && res.error) toast(res.error, "err");
  }

  function handleRowSelect(id, ctrl, shift, list, autoOpenDrawer = true) {
    blurFocusedButton();
    const prevPrimary = state.primarySelectedId;
    if (shift) {
      if (state.selectionAnchorId === null) {
        state.selectedIds.clear();
        state.selectedIds.add(id);
        state.primarySelectedId = id;
        state.selectionAnchorId = id;
      } else {
        const idxA = list.findIndex((x) => x.id === state.selectionAnchorId);
        const idxB = list.findIndex((x) => x.id === id);
        if (idxA >= 0 && idxB >= 0) {
          if (!ctrl) state.selectedIds.clear();
          const [lo, hi] = idxA < idxB ? [idxA, idxB] : [idxB, idxA];
          for (let i = lo; i <= hi; i++) state.selectedIds.add(list[i].id);
          state.primarySelectedId = id;
        } else {
          state.selectedIds.clear();
          state.selectedIds.add(id);
          state.primarySelectedId = id;
          state.selectionAnchorId = id;
        }
      }
    } else if (ctrl) {
      if (state.selectedIds.has(id)) {
        state.selectedIds.delete(id);
        if (state.primarySelectedId === id) {
          state.primarySelectedId = state.selectedIds.size ? Array.from(state.selectedIds)[0] : null;
        }
        if (state.selectionAnchorId === id) {
          state.selectionAnchorId = state.primarySelectedId;
        }
      } else {
        state.selectedIds.add(id);
        state.primarySelectedId = id;
        state.selectionAnchorId = id;
      }
    } else {
      state.selectedIds.clear();
      state.selectedIds.add(id);
      state.primarySelectedId = id;
      state.selectionAnchorId = id;
      if (autoOpenDrawer && !state.drawerExpanded) {
        state.drawerExpanded = true;
        saveUiPrefs();
      }
    }
    state.fileEditTorrentId = null;
    state.fileEditDirty = false;
    if (state.primarySelectedId !== prevPrimary) {
      state.fileFilter = "";
      state.collapsedFolders.clear();
    }
    renderAll();
    pollState(true);
  }

  function clearSelection() {
    blurFocusedButton();
    if (state.selectedIds.size === 0 && state.primarySelectedId === null) return;
    state.selectedIds.clear();
    state.primarySelectedId = null;
    state.selectionAnchorId = null;
    state.fileEditTorrentId = null;
    state.fileEditDirty = false;
    renderAll();
  }

  function handleQuickAction(act, id) {
    const item = (state.snapshot?.torrents || []).find((x) => x.id === id);
    if (!item) return;
    if (act === "pause") {
      apiPost("/api/torrents/action", { action: "pause", ids: [id] }).then((r) => {
        if (r && !r.ok && r.error) toast(r.error, "warn");
        pollState(true);
      });
    }
    else if (act === "resume") {
      apiPost("/api/torrents/action", { action: "resume", ids: [id] }).then((r) => {
        if (r && !r.ok && r.error) toast(r.error, "warn");
        pollState(true);
      });
    }
    else if (act === "folder") openTorrentFolder(id);
    else if (act === "delete") requestDelete([item]);
    else if (act === "stream" && item.primary_media_file) {
      openStreamPlayer(item.id, item.primary_media_file[0], item.primary_media_file[1]);
    }
  }

  // =========================================================================
  // Bottom Inspector Panel (Diffed — Preserves Selection & Scroll Position)
  // =========================================================================
  function renderDrawer() {
    if (!state.snapshot) return;
    const drawer = document.getElementById("detailsDrawer");
    const resizer = document.getElementById("drawerResizer");
    const body = document.getElementById("drawerBody");
    const chev = document.getElementById("drawerChevron");

    drawer.classList.toggle("collapsed", !state.drawerExpanded);
    resizer.classList.toggle("hidden", !state.drawerExpanded);
    body.classList.toggle("hidden", !state.drawerExpanded);
    const icoName = state.drawerExpanded ? "chevron-down" : "chevron-up";
    if (chev._ico !== icoName) {
      chev._ico = icoName;
      chev.innerHTML = svgInner(icoName);
    }

    const sel = getSelectedTorrent();
    const det = state.snapshot.selected_details;
    const selTitleEl = document.getElementById("drawerSelectedTitle");
    if (selTitleEl) {
      if (sel) {
        selTitleEl.textContent = sel.name;
        selTitleEl.title = sel.name;
        selTitleEl.classList.remove("hidden");
      } else {
        selTitleEl.textContent = "";
        selTitleEl.classList.add("hidden");
      }
    }
    document.getElementById("tabFilesCnt").textContent = sel ? sel.files.length : 0;
    document.getElementById("tabPeersCnt").textContent = sel ? sel.peers_live : 0;
    document.getElementById("tabTrackersCnt").textContent = sel ? sel.trackers.length : 0;
    document.getElementById("tabLogsCnt").textContent = state.snapshot.logs_count ?? (state.snapshot.logs || []).length;

    document.querySelectorAll("#drawerTabs .dtab").forEach((b) => {
      const isActive = b.getAttribute("data-tab") === state.drawerTab;
      b.classList.toggle("active", isActive);
      b.setAttribute("aria-selected", isActive ? "true" : "false");
    });
    const paneIds = {
      general: "paneGeneral",
      files: "paneFiles",
      peers: "panePeers",
      trackers: "paneTrackers",
      graph: "paneGraph",
      logs: "paneLogs",
    };
    Object.entries(paneIds).forEach(([k, id]) => {
      document.getElementById(id).classList.toggle("active", state.drawerTab === k);
    });

    if (!state.drawerExpanded) return;
    if (state.drawerTab === "general") renderGeneralPane(sel, det);
    else if (state.drawerTab === "files") renderFilesPane(sel);
    else if (state.drawerTab === "peers") renderPeersPane(sel, det);
    else if (state.drawerTab === "trackers") renderTrackersPane(sel);
    else if (state.drawerTab === "graph") renderSpeedGraphPane();
    else if (state.drawerTab === "logs") renderLogsPane();
  }

  function renderGeneralPane(sel, det) {
    const pane = document.getElementById("paneGeneral");
    if (!sel) {
      const emptyKey = `empty|${lang()}`;
      if (state.generalStructKey !== emptyKey) {
        state.generalStructKey = emptyKey;
        state.lastPieceMapKey = "";
        pane.innerHTML = `<div class="pane-empty">${t("Торрент не выбран", "No torrent selected")}</div>`;
      }
      return;
    }

    const meta = state.settings?.torrent_meta?.[sel.info_hash];
    const displayErr = sel.state === "missing"
      ? t(
          "Файл утерян — верните файлы в папку загрузки или выберите «Скачать заново»",
          "Files missing — restore them to the download folder or choose 'Re-download'"
        )
      : (sel.error_message || "");
    const structKey = `${sel.id}|${lang()}|${displayErr}|${sel.output_folder}|${meta?.category || ""}|${meta?.added_at || ""}|${meta?.created_by || ""}|${meta?.comment || ""}`;

    if (state.generalStructKey !== structKey) {
      state.generalStructKey = structKey;
      state.lastPieceMapKey = "";
      pane.innerHTML = `
        <div class="piece-map-head">
          <span>${t("Карта кусков", "Pieces")}</span>
          <strong id="genPieces" class="num"></strong>
        </div>
        <canvas id="pieceMapCanvas" class="piece-map-canvas"></canvas>
        ${displayErr ? `<div class="gen-error"><span class="gen-error-msg">${escHtml(displayErr)}</span>${sel.state === "missing" ? `<button id="btnGenRedownload" type="button" class="btn btn-primary btn-xs">${svgIcon("arrow-down")}<span>${t("Скачать заново", "Re-download")}</span></button>` : ""}</div>` : ""}
        <div class="gen-grid">
          <div class="info-card">
            <h4>${t("Передача", "Transfer")}</h4>
            <div class="kv-table num">
              <span class="kv-k">${t("Скачано", "Downloaded")}</span><span id="genDl" class="kv-v"></span>
              <span class="kv-k">${t("Отдано", "Uploaded")}</span><span id="genUl" class="kv-v"></span>
              <span class="kv-k">${t("Загрузка", "Down speed")}</span><span id="genDlSpd" class="kv-v"></span>
              <span class="kv-k">${t("Отдача", "Up speed")}</span><span id="genUlSpd" class="kv-v"></span>
              <span class="kv-k">${t("Осталось", "ETA")}</span><span id="genEta" class="kv-v"></span>
              <span class="kv-k">${t("Рейтинг", "Ratio")}</span><span id="genRatio" class="kv-v"></span>
              <span class="kv-k">${t("Пиры / Сиды", "Peers / Seeds")}</span><span id="genPeers" class="kv-v"></span>
            </div>
          </div>
          <div class="info-card">
            <h4>${t("Сведения", "Information")}</h4>
            <div class="kv-table">
              <span class="kv-k">Info-Hash</span>
              <span class="kv-v with-action mono">
                <span class="selectable" style="min-width:0;overflow:hidden;text-overflow:ellipsis">${sel.info_hash}</span>
                <button class="mini-icon-btn" id="btnGenCopyHash" title="${t("Копировать", "Copy")}">${svgIcon("copy")}</button>
              </span>
              <span class="kv-k">${t("Папка", "Save path")}</span>
              <span class="kv-v with-action">
                <span class="selectable" style="min-width:0;overflow:hidden;text-overflow:ellipsis" title="${escHtml(sel.output_folder)}">${escHtml(sel.output_folder)}</span>
                <button class="mini-icon-btn" id="btnGenOpenDir" title="${t("Открыть", "Open")}">${svgIcon("folder-open")}</button>
              </span>
              <span class="kv-k">${t("Файлы / Куски", "Files / Pieces")}</span><span id="genFiles" class="kv-v num"></span>
              ${meta?.category ? `<span class="kv-k">${t("Категория", "Category")}</span><span class="kv-v">${escHtml(displayCategory(meta.category))}</span>` : ""}
              ${meta?.added_at ? `<span class="kv-k">${t("Добавлен", "Added")}</span><span class="kv-v num">${new Date(meta.added_at).toLocaleString(lang() === "en" ? "en-US" : "ru-RU")}</span>` : ""}
              ${meta?.created_by ? `<span class="kv-k">${t("Создан в", "Created by")}</span><span class="kv-v selectable" title="${escHtml(meta.created_by)}">${escHtml(meta.created_by)}</span>` : ""}
              ${meta?.comment ? `<span class="kv-k">${t("Комментарий", "Comment")}</span><span class="kv-v wrap">${escHtml(meta.comment)}</span>` : ""}
            </div>
          </div>
        </div>`;

      document.getElementById("btnGenCopyHash").onclick = () => copyText(sel.info_hash, t("Info-Hash скопирован", "Info-Hash copied"));
      document.getElementById("btnGenOpenDir").onclick = () => openTorrentFolder(sel.id);
      const genRedl = document.getElementById("btnGenRedownload");
      if (genRedl) {
        genRedl.onclick = async () => {
          if (genRedl.disabled) return;
          genRedl.disabled = true;
          try {
            const res = await apiPost("/api/torrents/action", { action: "redownload", ids: [sel.id] });
            if (res?.ok) toast(t("Повторная загрузка запущена", "Re-download started"), "ok");
            else if (res?.error) toast(res.error, "err");
            pollState(true);
          } finally {
            genRedl.disabled = false;
          }
        };
      }
    }

    const hasBins = det && det.torrent_id === sel.id && det.piece_bins && det.piece_bins.length > 0;
    const piecesStr = hasBins
      ? `${det.have_pieces} / ${det.total_pieces} (${(sel.progress * 100).toFixed(1)}%)`
      : `${(sel.progress * 100).toFixed(1)}%`;

    const setTxt = (id, v) => {
      const el = document.getElementById(id);
      if (el && el.textContent !== v) el.textContent = v;
    };
    setTxt("genPieces", piecesStr);
    setTxt("genDl", `${fmtBytes(sel.downloaded_bytes)} / ${fmtBytes(sel.total_bytes)}`);
    setTxt("genUl", fmtBytes(sel.uploaded_bytes));
    setTxt("genDlSpd", fmtSpeed(sel.download_speed_bps));
    setTxt("genUlSpd", fmtSpeed(sel.upload_speed_bps));
    setTxt("genEta", fmtEta(sel.eta_secs));
    setTxt("genRatio", (sel.ratio || 0).toFixed(2));
    setTxt("genPeers", `${sel.peers_live} / ${sel.peers_seeders} (${sel.peers_seen})`);
    setTxt("genFiles", `${sel.files.length} / ${sel.total_pieces}`);

    const curTheme = document.documentElement.getAttribute("data-theme") || state.lastTheme || "";
    const pmKey = `${curTheme}|${sel.state}|${hasBins ? `${det.have_pieces}/${det.total_pieces}/${det.piece_bins.length}` : sel.progress.toFixed(3)}`;
    if (state.lastPieceMapKey !== pmKey) {
      if (drawPieceMap(hasBins ? det.piece_bins : null, sel.progress, sel.state)) {
        state.lastPieceMapKey = pmKey;
      }
    }
  }

  function redrawVisibleCanvases() {
    if (!state.snapshot || !state.drawerExpanded) return;
    if (state.drawerTab === "graph") {
      renderSpeedGraphPane();
    } else if (state.drawerTab === "general") {
      state.lastPieceMapKey = "";
      renderGeneralPane(getSelectedTorrent(), state.snapshot.selected_details);
    }
  }

  function drawPieceMap(bins, progress, displayState) {
    const canvas = document.getElementById("pieceMapCanvas");
    if (!canvas) return false;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    if (rect.width < 10) return false;
    const cw = Math.round(rect.width * dpr);
    const ch = Math.round(rect.height * dpr);
    if (canvas.width !== cw || canvas.height !== ch) {
      canvas.width = cw;
      canvas.height = ch;
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const w = rect.width, h = rect.height;

    const cs = getComputedStyle(document.documentElement);
    const colVar = displayState === "completed"
      ? "--text-muted"
      : displayState === "paused"
        ? "--amber"
        : (displayState === "error" || displayState === "missing")
          ? "--red"
          : "--accent-strong";
    const fillCol = cs.getPropertyValue(colVar).trim();
    ctx.clearRect(0, 0, w, h);

    if (bins && bins.length > 0) {
      const segW = w / bins.length;
      for (let i = 0; i < bins.length; i++) {
        const f = bins[i];
        if (f <= 0.001) continue;
        ctx.globalAlpha = f >= 0.99 ? 1.0 : 0.35 + f * 0.6;
        ctx.fillStyle = fillCol;
        ctx.fillRect(i * segW, 0, Math.ceil(segW + 0.4), h);
      }
      ctx.globalAlpha = 1;
    } else if (progress > 0.001) {
      ctx.fillStyle = fillCol;
      ctx.fillRect(0, 0, w * Math.min(1, progress), h);
    }
    return true;
  }

  function buildFileTree(files, filterQuery) {
    const q = (filterQuery || "").trim().toLowerCase();
    const root = { name: "", path: "", children: new Map(), files: [] };
    for (const f of files) {
      if (q && !f.path.toLowerCase().includes(q)) continue;
      const parts = f.path.replace(/\\/g, "/").split("/");
      let node = root;
      for (let i = 0; i < parts.length - 1; i++) {
        const p = parts[i];
        const full = node.path ? `${node.path}/${p}` : p;
        if (!node.children.has(p)) node.children.set(p, { name: p, path: full, children: new Map(), files: [] });
        node = node.children.get(p);
      }
      node.files.push({ ...f, leafName: parts[parts.length - 1] });
    }
    return root;
  }

  function collectTreeFiles(node, out = []) {
    for (const child of node.children.values()) collectTreeFiles(child, out);
    for (const f of node.files) out.push(f);
    return out;
  }

  function collectFolderPaths(node, out = []) {
    for (const child of node.children.values()) {
      out.push(child.path);
      collectFolderPaths(child, out);
    }
    return out;
  }

  function renderFileTreeNodes(node, depth, opts) {
    let html = "";
    const sortMode = opts.sortMode || "name";
    const folders = Array.from(node.children.values());
    if (sortMode === "size_desc" || sortMode === "size_asc") {
      const sizeOf = (folder) => collectTreeFiles(folder).reduce((s, f) => s + f.size, 0);
      folders.sort((a, b) => sortMode === "size_desc" ? sizeOf(b) - sizeOf(a) : sizeOf(a) - sizeOf(b));
    } else {
      folders.sort((a, b) => a.name.localeCompare(b.name));
    }
    const files = [...node.files];
    if (sortMode === "size_desc") files.sort((a, b) => b.size - a.size || a.leafName.localeCompare(b.leafName));
    else if (sortMode === "size_asc") files.sort((a, b) => a.size - b.size || a.leafName.localeCompare(b.leafName));
    else files.sort((a, b) => a.leafName.localeCompare(b.leafName));

    for (const folder of folders) {
      const collapsed = opts.collapsedSet.has(folder.path);
      const subFiles = collectTreeFiles(folder);
      const totalSize = subFiles.reduce((s, f) => s + f.size, 0);
      const checkedCnt = subFiles.filter((f) => opts.isChecked(f)).length;
      const allChk = checkedCnt === subFiles.length && subFiles.length > 0;
      const indet = checkedCnt > 0 && checkedCnt < subFiles.length;

      html += `<div class="ft-row" style="padding-left:${8 + depth * 18}px">
        <button class="ft-folder-toggle" data-ft-toggle="${escHtml(folder.path)}">${svgIcon(collapsed ? "chevron-right" : "chevron-down")}</button>
        <input type="checkbox" data-ft-folder="${escHtml(folder.path)}" ${allChk ? "checked" : ""} data-indet="${indet ? "1" : "0"}" />
        ${svgIcon("folder")}
        <span class="ft-name" title="${escHtml(folder.path)}">${escHtml(folder.name)}</span>
        <span class="ft-size num">${fmtBytes(totalSize)}</span>
        ${opts.showProgress ? `<span class="ft-prog"></span><span class="ft-actions"></span>` : ""}
      </div>`;
      if (!collapsed) html += renderFileTreeNodes(folder, depth + 1, opts);
    }

    for (const f of files) {
      const checked = opts.isChecked(f);
      const prog = f.size > 0 ? Math.min(100, (f.downloaded / f.size) * 100) : 100;
      html += `<div class="ft-row" data-ft-row="${f.index}" style="padding-left:${8 + depth * 18 + (node.children.size || depth > 0 ? 18 : 0)}px">
        <input type="checkbox" data-ft-file="${f.index}" ${checked ? "checked" : ""} />
        ${svgIcon(f.is_media ? "film" : "file")}
        <span class="ft-name ${!checked ? "excluded" : ""}" title="${escHtml(f.path)}">${escHtml(f.leafName)}</span>
        <span class="ft-size num">${fmtBytes(f.size)}</span>
        ${
          opts.showProgress
            ? `<span class="ft-prog">
                 <div class="progress-track"><div class="progress-fill ${prog >= 99.9 ? "green" : ""}" data-ft-pfill="${f.index}" style="width:${prog.toFixed(1)}%"></div></div>
                 <span class="num" data-ft-ppct="${f.index}">${prog.toFixed(0)}%</span>
               </span>
               <span class="ft-actions">
                 ${f.is_media ? `<button class="stream-btn" data-ft-stream="${f.index}" data-ft-fname="${escHtml(f.path)}">${svgIcon("play-circle")}${t("Стрим", "Stream")}</button>` : ""}
                 <button class="mini-icon-btn" data-ft-open-idx="${f.index}" title="${t("Открыть", "Open")}">${svgIcon("folder-open")}</button>
               </span>`
            : ""
        }
      </div>`;
    }
    return html;
  }

  function renderFilesPane(sel) {
    const pane = document.getElementById("paneFiles");
    if (!sel) {
      const key = `empty|${lang()}`;
      if (state.filesStructKey !== key) {
        state.filesStructKey = key;
        pane.innerHTML = `<div class="pane-empty">${t("Торрент не выбран", "No torrent selected")}</div>`;
      }
      return;
    }
    if (!sel.files || sel.files.length === 0) {
      const key = `meta|${sel.id}|${lang()}`;
      if (state.filesStructKey !== key) {
        state.filesStructKey = key;
        pane.innerHTML = `<div class="pane-empty">${t("Ожидание метаданных...", "Waiting for metadata...")}</div>`;
      }
      return;
    }

    if (state.fileEditTorrentId !== sel.id || !state.fileEditDirty) {
      state.fileEditTorrentId = sel.id;
      state.fileEditMap = new Map(sel.files.map((f) => [f.index, f.included]));
      state.fileEditDirty = false;
    }

    const collapsedKey = Array.from(state.collapsedFolders).sort().join("|");
    const editSig = sel.files.map((f) => (state.fileEditMap.get(f.index) ? "1" : "0")).join("");
    const structKey = `${sel.id}|${lang()}|${state.fileFilter}|${state.fileEditDirty ? 1 : 0}|${sel.files.length}|${collapsedKey}|${editSig}`;

    // Fast path: patch live download progress in place without destroying tree or resetting scroll!
    if (state.filesStructKey === structKey) {
      const treeEl = document.getElementById("drawerFileTree");
      if (treeEl) {
        for (const f of sel.files) {
          const fill = treeEl.querySelector(`[data-ft-pfill="${f.index}"]`);
          const pctEl = treeEl.querySelector(`[data-ft-ppct="${f.index}"]`);
          if (fill && pctEl) {
            const prog = f.size > 0 ? Math.min(100, (f.downloaded / f.size) * 100) : 100;
            const w = `${prog.toFixed(1)}%`;
            if (fill.style.width !== w) fill.style.width = w;
            fill.classList.toggle("green", prog >= 99.9);
            const pt = `${prog.toFixed(0)}%`;
            if (pctEl.textContent !== pt) pctEl.textContent = pt;
          }
        }
        return;
      }
    }

    const prevTree = document.getElementById("drawerFileTree");
    const prevScrollTop = prevTree ? prevTree.scrollTop : 0;
    const activeFocus = document.activeElement && document.activeElement.id === "drawerFileFilter";
    const caretPos = activeFocus ? document.activeElement.selectionStart : null;

    state.filesStructKey = structKey;
    const selectedFiles = sel.files.filter((f) => state.fileEditMap.get(f.index));
    const selectedCnt = selectedFiles.length;
    const selectedBytes = selectedFiles.reduce((s, f) => s + (f.size || 0), 0);
    const tree = buildFileTree(sel.files, state.fileFilter);
    const allFolderPaths = collectFolderPaths(tree);
    const visibleFiles = collectTreeFiles(tree);
    const hasMatches = tree.children.size > 0 || tree.files.length > 0;
    const treeHtml = hasMatches
      ? renderFileTreeNodes(tree, 0, {
          collapsedSet: state.collapsedFolders,
          isChecked: (f) => state.fileEditMap.get(f.index) ?? f.included,
          showProgress: true,
        })
      : `<div class="pane-empty" style="padding:1.25rem">${t("Ничего не найдено", "No matching files")}</div>`;

    const hasFilter = Boolean((state.fileFilter || "").trim());
    pane.innerHTML = `
      <div class="files-toolbar">
        <div class="files-toolbar-left">
          <button id="btnFSelectAll" class="btn btn-secondary btn-xs">${hasFilter ? t("Выбрать видимые", "Select visible") : t("Выбрать все", "Select all")}</button>
          <button id="btnFSelectNone" class="btn btn-secondary btn-xs">${hasFilter ? t("Снять видимые", "Deselect visible") : t("Снять все", "Deselect all")}</button>
          ${allFolderPaths.length > 0 ? `<button id="btnFExpandAll" class="btn btn-ghost btn-xs">${t("Развернуть", "Expand")}</button><button id="btnFCollapseAll" class="btn btn-ghost btn-xs">${t("Свернуть", "Collapse")}</button>` : ""}
          ${state.fileEditDirty ? `<button id="btnFReset" class="btn btn-ghost btn-xs">${t("Сбросить", "Reset")}</button>` : ""}
          <button id="btnFApply" class="btn btn-primary btn-xs" ${!state.fileEditDirty || selectedCnt === 0 ? "disabled" : ""}>
            ${t("Применить", "Apply")} (${selectedCnt})
          </button>
        </div>
        <span class="files-sel-summary num">${t("Выбрано", "Selected")}: ${selectedCnt}/${sel.files.length} (${fmtBytes(selectedBytes)})</span>
        <input id="drawerFileFilter" class="mini-search" type="text" value="${escHtml(state.fileFilter)}" placeholder="${t("Фильтр...", "Filter...")}" />
      </div>
      <div class="file-tree-list" id="drawerFileTree">${treeHtml}</div>`;

    pane.querySelectorAll('input[data-indet="1"]').forEach((cb) => { cb.indeterminate = true; });

    const treeEl = document.getElementById("drawerFileTree");
    treeEl.scrollTop = prevScrollTop;

    const fInput = document.getElementById("drawerFileFilter");
    if (activeFocus) {
      fInput.focus();
      if (caretPos !== null) fInput.setSelectionRange(caretPos, caretPos);
    }
    fInput.oninput = () => { state.fileFilter = fInput.value; renderFilesPane(sel); };

    document.getElementById("btnFSelectAll").onclick = () => {
      const targets = hasFilter ? visibleFiles : sel.files;
      targets.forEach((f) => state.fileEditMap.set(f.index, true));
      state.fileEditDirty = true;
      renderFilesPane(sel);
    };
    document.getElementById("btnFSelectNone").onclick = () => {
      const targets = hasFilter ? visibleFiles : sel.files;
      targets.forEach((f) => state.fileEditMap.set(f.index, false));
      state.fileEditDirty = true;
      renderFilesPane(sel);
    };
    const expandBtn = document.getElementById("btnFExpandAll");
    if (expandBtn) {
      expandBtn.onclick = () => { state.collapsedFolders.clear(); renderFilesPane(sel); };
    }
    const collapseBtn = document.getElementById("btnFCollapseAll");
    if (collapseBtn) {
      collapseBtn.onclick = () => {
        state.collapsedFolders = new Set(allFolderPaths);
        renderFilesPane(sel);
      };
    }
    const resetBtn = document.getElementById("btnFReset");
    if (resetBtn) {
      resetBtn.onclick = () => {
        state.fileEditMap = new Map(sel.files.map((f) => [f.index, f.included]));
        state.fileEditDirty = false;
        renderFilesPane(sel);
      };
    }
    const applyBtn = document.getElementById("btnFApply");
    applyBtn.onclick = async () => {
      const only = [];
      state.fileEditMap.forEach((v, k) => { if (v) only.push(k); });
      if (only.length === 0 || applyBtn.disabled) return;
      applyBtn.disabled = true;
      try {
        const res = await apiPost("/api/torrents/action", { action: "update_files", id: sel.id, only_files: only });
        if (res.ok) {
          if (state.fileEditTorrentId === sel.id) {
            state.fileEditDirty = false;
          }
          toast(t("Выбор файлов применён", "File selection applied"), "ok");
          pollState(true);
        } else {
          toast(res.error || t("Ошибка применения выбора файлов", "Failed to apply file selection"), "err");
          applyBtn.disabled = false;
        }
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
        applyBtn.disabled = false;
      }
    };

    treeEl.querySelectorAll("[data-ft-toggle]").forEach((btn) => {
      btn.onclick = () => {
        const p = btn.getAttribute("data-ft-toggle");
        if (state.collapsedFolders.has(p)) state.collapsedFolders.delete(p);
        else state.collapsedFolders.add(p);
        renderFilesPane(sel);
      };
    });
    treeEl.querySelectorAll("[data-ft-file]").forEach((cb) => {
      cb.onchange = () => {
        state.fileEditMap.set(Number(cb.getAttribute("data-ft-file")), cb.checked);
        state.fileEditDirty = true;
        renderFilesPane(sel);
      };
    });
    treeEl.querySelectorAll("[data-ft-folder]").forEach((cb) => {
      cb.onchange = () => {
        const prefix = cb.getAttribute("data-ft-folder") + "/";
        const q = (state.fileFilter || "").trim().toLowerCase();
        sel.files.forEach((f) => {
          const norm = f.path.replace(/\\/g, "/");
          if (norm.startsWith(prefix) && (!q || f.path.toLowerCase().includes(q))) {
            state.fileEditMap.set(f.index, cb.checked);
          }
        });
        state.fileEditDirty = true;
        renderFilesPane(sel);
      };
    });
    treeEl.querySelectorAll("[data-ft-open-idx]").forEach((btn) => {
      btn.onclick = async () => {
        const res = await apiPost("/api/torrents/action", {
          action: "open_file",
          id: sel.id,
          file_index: Number(btn.getAttribute("data-ft-open-idx")),
        });
        if (res && !res.ok && res.error) toast(res.error, "err");
      };
    });
    treeEl.querySelectorAll("[data-ft-stream]").forEach((btn) => {
      btn.onclick = () => openStreamPlayer(sel.id, Number(btn.getAttribute("data-ft-stream")), btn.getAttribute("data-ft-fname"));
    });
  }

  function renderPeersPane(sel, det) {
    const pane = document.getElementById("panePeers");
    if (!sel) {
      const fp = `empty|${lang()}`;
      if (state.peersFp !== fp) {
        state.peersFp = fp;
        pane.innerHTML = `<div class="pane-empty">${t("Торрент не выбран", "No torrent selected")}</div>`;
      }
      return;
    }
    const rawPeers = det && det.torrent_id === sel.id ? det.peers || [] : [];
    const fp = `${sel.id}|${lang()}|${state.peersSortCol}|${state.peersSortAsc ? 1 : 0}|${state.peersActiveOnly ? 1 : 0}|${rawPeers.map((p) => `${p.address}:${p.state}:${p.downloaded}:${p.uploaded}:${p.pieces}:${p.errors}`).join(";")}`;
    if (state.peersFp === fp) return;
    state.peersFp = fp;

    const prevWrap = pane.querySelector(".peers-table-wrap");
    const prevScroll = prevWrap ? prevWrap.scrollTop : 0;
    const activeCnt = rawPeers.filter((p) => p.state === "live").length;
    let peers = state.peersActiveOnly ? rawPeers.filter((p) => p.state === "live") : [...rawPeers];

    const col = state.peersSortCol;
    const mul = state.peersSortAsc ? 1 : -1;
    peers.sort((a, b) => {
      if (col === "downloaded" || col === "uploaded" || col === "pieces" || col === "errors") {
        return ((a[col] || 0) - (b[col] || 0)) * mul;
      }
      const va = col === "state" ? peerStateLabel(a.state) : String(a[col] || "");
      const vb = col === "state" ? peerStateLabel(b.state) : String(b[col] || "");
      return va.localeCompare(vb) * mul;
    });

    const pCols = [
      ["address", t("IP:Порт", "IP:Port")],
      ["client_name", t("Клиент", "Client")],
      ["conn_kind", t("Протокол", "Protocol")],
      ["state", t("Статус", "State")],
      ["downloaded", t("Скачано", "Downloaded")],
      ["uploaded", t("Отдано", "Uploaded")],
      ["pieces", t("Куски", "Pieces")],
      ["errors", t("Ошибки", "Errors")],
    ];

    const barHtml = `<div class="peers-toolbar">
      <span class="peers-summary num">${t("Активных", "Active")}: ${activeCnt} / ${rawPeers.length}</span>
      <label class="check-label"><input id="chkPeersActiveOnly" type="checkbox" class="toggle toggle-sm" ${state.peersActiveOnly ? "checked" : ""} /><span>${t("Только активные", "Active only")}</span></label>
    </div>`;

    if (peers.length === 0) {
      pane.innerHTML = `${barHtml}<div class="pane-empty">${rawPeers.length === 0 ? t("Нет подключённых пиров", "No connected peers") : t("Нет активных пиров", "No active peers")}</div>`;
    } else {
      pane.innerHTML = `${barHtml}<div class="peers-table-wrap"><table class="sub-table num">
        <thead><tr>${pCols.map(([k, lbl]) => {
          const sorted = col === k;
          const arrow = sorted ? (state.peersSortAsc ? " ▲" : " ▼") : "";
          return `<th class="sortable ${sorted ? "sorted" : ""}" data-psort="${k}">${lbl}${arrow}</th>`;
        }).join("")}</tr></thead>
        <tbody>${peers.map((p) => `<tr>
          <td class="mono">${escHtml(p.address)}</td>
          <td>${escHtml(p.client_name)}</td>
          <td>${escHtml(p.conn_kind)}</td>
          <td>${escHtml(peerStateLabel(p.state))}</td>
          <td style="color:var(--accent)">${fmtBytes(p.downloaded)}</td>
          <td style="color:var(--green)">${fmtBytes(p.uploaded)}</td>
          <td>${p.pieces}</td>
          <td style="color:${p.errors > 0 ? "var(--red)" : "var(--text-muted)"}">${p.errors}</td>
        </tr>`).join("")}</tbody>
      </table></div>`;
      const newWrap = pane.querySelector(".peers-table-wrap");
      if (newWrap) newWrap.scrollTop = prevScroll;
      pane.querySelectorAll("[data-psort]").forEach((th) => {
        th.onclick = () => {
          const k = th.getAttribute("data-psort");
          if (state.peersSortCol === k) state.peersSortAsc = !state.peersSortAsc;
          else {
            state.peersSortCol = k;
            state.peersSortAsc = k === "address" || k === "client_name" || k === "conn_kind" || k === "state";
          }
          renderPeersPane(sel, det);
        };
      });
    }
    const chk = document.getElementById("chkPeersActiveOnly");
    if (chk) {
      chk.onchange = () => {
        state.peersActiveOnly = chk.checked;
        renderPeersPane(sel, det);
      };
    }
  }

  function renderTrackersPane(sel) {
    const pane = document.getElementById("paneTrackers");
    if (!sel) {
      const fp = `empty|${lang()}`;
      if (state.trackersFp !== fp) {
        state.trackersFp = fp;
        pane.innerHTML = `<div class="pane-empty">${t("Торрент не выбран", "No torrent selected")}</div>`;
      }
      return;
    }
    const trackers = sel.trackers || [];
    const isLive = !isTorrentStopped(sel.state);
    const fp = `${sel.id}|${isLive ? 1 : 0}|${lang()}|${trackers.join("\0")}`;
    if (state.trackersFp === fp) return;
    state.trackersFp = fp;

    const barHtml = `<div class="trackers-toolbar">
      <span style="font-size:0.7188rem;color:var(--text-muted)">${t("Трекеры и DHT", "Trackers & DHT")} (${trackers.length})</span>
      <button id="btnReannounceSel" class="btn btn-secondary btn-xs" ${isLive ? "" : "disabled"}>
        ${svgIcon("refresh-cw")}
        <span>${t("Обновить трекеры и пиров", "Reannounce & refresh peers")}</span>
      </button>
    </div>`;

    if (trackers.length === 0) {
      pane.innerHTML = `${barHtml}<div class="pane-empty">${t("Трекеры отсутствуют (DHT / PEX / LSD)", "No trackers (DHT / PEX / LSD)")}</div>`;
    } else {
      pane.innerHTML = `${barHtml}${trackers
        .map((u, idx) => `<div class="tracker-row">
          <span class="mono selectable tracker-url" title="${escHtml(u)}"><span style="color:var(--text-muted)">${idx + 1}.</span> ${escHtml(u)}</span>
          <button class="mini-icon-btn" data-copy-tr="${escHtml(u)}">${svgIcon("copy")}</button>
        </div>`)
        .join("")}`;
    }
    const reannBtn = document.getElementById("btnReannounceSel");
    if (reannBtn) {
      reannBtn.onclick = async () => {
        if (reannBtn.disabled) return;
        reannBtn.disabled = true;
        try {
          const res = await apiPost("/api/torrents/action", { action: "reannounce", ids: [sel.id] });
          if (res.ok) toast(t("Анонс трекеров и DHT обновлён", "Trackers & DHT reannounced"), "ok");
          else toast(res.error || "Error", "err");
          pollState(true);
        } finally {
          reannBtn.disabled = false;
        }
      };
    }
    pane.querySelectorAll("[data-copy-tr]").forEach((btn) => {
      btn.onclick = () => copyText(btn.getAttribute("data-copy-tr"), t("URL скопирован", "URL copied"));
    });
  }

  function getFilteredLogs() {
    const logs = state.snapshot?.logs || [];
    const lvl = state.logLevelFilter;
    const q = (state.logSearch || "").trim().toLowerCase();
    const isEn = lang() === "en";
    return logs.filter((l) => {
      if (lvl === "error" && l.level !== "error") return false;
      if (lvl === "warn" && l.level !== "warn" && l.level !== "error") return false;
      if (q) {
        const msg = (isEn && l.message_en) ? l.message_en : l.message;
        if (!`${l.timestamp} ${l.level} ${msg}`.toLowerCase().includes(q)) return false;
      }
      return true;
    });
  }

  function renderLogsPane() {
    const seq = `${state.snapshot.log_seq ?? 0}|${lang()}|${state.logLevelFilter}|${state.logSearch}`;
    if (state.renderedLogSeq === seq) return;
    state.renderedLogSeq = seq;

    const list = document.getElementById("logsList");
    const allLogs = state.snapshot.logs || [];
    if (allLogs.length === 0) {
      list.innerHTML = `<div class="pane-empty" style="height:100%">${t("Журнал пуст", "No log entries")}</div>`;
      return;
    }
    const logs = getFilteredLogs();
    if (logs.length === 0) {
      list.innerHTML = `<div class="pane-empty" style="height:100%">${t("Нет подходящих записей", "No matching log entries")}</div>`;
      return;
    }
    const atBottom = list.scrollHeight - list.scrollTop - list.clientHeight < 30;
    const isEn = lang() === "en";
    list.innerHTML = logs
      .map((l) => {
        const msg = (isEn && l.message_en) ? l.message_en : l.message;
        return `<div class="log-line">
        <span class="log-ts">${escHtml(l.timestamp)}</span>
        <span class="log-lvl ${l.level}">[${l.level.toUpperCase().slice(0, 4)}]</span>
        <span>${escHtml(msg)}</span>
      </div>`;
      })
      .join("");
    if (atBottom) list.scrollTop = list.scrollHeight;
  }

  function renderSpeedGraphPane() {
    const snap = state.snapshot;
    if (!snap) return;
    const sel = getSelectedTorrent();
    const selBtn = document.getElementById("graphScopeSel");
    const allBtn = document.getElementById("graphScopeAll");
    if (selBtn) selBtn.disabled = !sel;
    const useSel = state.graphScope === "selected" && sel;
    if (allBtn) allBtn.classList.toggle("active", !useSel);
    if (selBtn) selBtn.classList.toggle("active", !!useSel);

    const curDl = useSel ? sel.download_speed_bps : snap.total_download_bps;
    const curUl = useSel ? sel.upload_speed_bps : snap.total_upload_bps;
    document.getElementById("grCurDl").textContent = fmtSpeed(curDl);
    document.getElementById("grCurUl").textContent = fmtSpeed(curUl);

    const canvas = document.getElementById("speedGraphCanvas");
    const rect = canvas.getBoundingClientRect();
    if (rect.width < 20 || rect.height < 20) return;

    const dpr = window.devicePixelRatio || 1;
    const cw = Math.round(rect.width * dpr);
    const ch = Math.round(rect.height * dpr);
    if (canvas.width !== cw || canvas.height !== ch) {
      canvas.width = cw;
      canvas.height = ch;
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const w = rect.width, h = rect.height;
    const scaleF = (state.appliedUiScale || state.settings?.ui_scale || 100) / 100;
    const padL = Math.round(70 * scaleF), padR = 14, padT = 10, padB = Math.round(20 * scaleF);
    const pw = w - padL - padR, ph = h - padT - padB;
    const hist = useSel ? (state.torrentSpeedHistory.get(sel.id) || []) : (snap.speed_history || []);
    const maxV = Math.max(50 * 1000, ...hist.map((p) => Math.max(p[0], p[1]))) * 1.15;
    document.getElementById("grPeak").textContent = fmtSpeed(maxV);

    const cs = getComputedStyle(document.documentElement);
    const colDl = cs.getPropertyValue("--accent").trim();
    const colUl = cs.getPropertyValue("--green").trim();
    const colMuted = cs.getPropertyValue("--text-muted").trim();
    const colGrid = cs.getPropertyValue("--border").trim();
    const colBg = cs.getPropertyValue("--bg-input").trim();

    ctx.clearRect(0, 0, w, h);
    ctx.font = `${Math.round(10.5 * scaleF)}px "Google Sans", "Segoe UI", system-ui, sans-serif`;
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";

    for (let i = 0; i <= 4; i++) {
      const f = i / 4;
      const y = padT + ph - f * ph;
      ctx.beginPath();
      ctx.moveTo(padL, y);
      ctx.lineTo(w - padR, y);
      ctx.strokeStyle = colGrid;
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.fillStyle = colMuted;
      ctx.fillText(fmtSpeed(maxV * f), padL - 7, y);
    }

    // X-axis time markers (-3m, -2m, -1m, now)
    const xTicks = [
      [0, t("-3м", "-3m"), "left"],
      [1 / 3, t("-2м", "-2m"), "center"],
      [2 / 3, t("-1м", "-1m"), "center"],
      [1, t("сейчас", "now"), "right"],
    ];
    ctx.fillStyle = colMuted;
    ctx.textBaseline = "top";
    for (const [frac, label, align] of xTicks) {
      ctx.textAlign = align;
      ctx.fillText(label, padL + frac * pw, padT + ph + 5);
    }

    const tip = document.getElementById("graphTooltip");
    if (hist.length < 2) {
      tip?.classList.add("hidden");
      return;
    }
    const cap = 180;
    const xFor = (i) => padL + ((cap - hist.length + i) / (cap - 1)) * pw;
    const yFor = (bps) => padT + ph - Math.min(1, bps / maxV) * ph;

    const drawLine = (idx, color) => {
      ctx.beginPath();
      for (let i = 0; i < hist.length; i++) {
        const x = xFor(i), y = yFor(hist[i][idx]);
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.strokeStyle = color;
      ctx.lineWidth = 1.75;
      ctx.stroke();

      ctx.lineTo(xFor(hist.length - 1), padT + ph);
      ctx.lineTo(xFor(0), padT + ph);
      ctx.closePath();
      ctx.fillStyle = color;
      ctx.globalAlpha = 0.1;
      ctx.fill();
      ctx.globalAlpha = 1;
    };

    drawLine(1, colUl);
    drawLine(0, colDl);

    if (state.graphHoverX !== null && state.graphHoverX >= padL && state.graphHoverX <= w - padR) {
      const slot = Math.round(((state.graphHoverX - padL) / pw) * (cap - 1));
      const startSlot = cap - hist.length;
      if (slot >= startSlot && slot - startSlot < hist.length) {
        const i = slot - startSlot;
        const [dl, ul] = hist[i];
        const x = xFor(i);
        const yDl = yFor(dl);
        const yUl = yFor(ul);
        ctx.beginPath();
        ctx.moveTo(x, padT);
        ctx.lineTo(x, padT + ph);
        ctx.strokeStyle = colMuted;
        ctx.lineWidth = 1;
        ctx.stroke();

        // Crisp hover dots on both curves
        for (const [yPt, col] of [[yUl, colUl], [yDl, colDl]]) {
          ctx.beginPath();
          ctx.arc(x, yPt, 3.5, 0, Math.PI * 2);
          ctx.fillStyle = col;
          ctx.fill();
          ctx.lineWidth = 1.5;
          ctx.strokeStyle = colBg;
          ctx.stroke();
        }

        const secsAgo = hist.length - 1 - i;
        const timeStr = secsAgo <= 1
          ? t("сейчас", "now")
          : secsAgo >= 60
            ? `-${Math.floor(secsAgo / 60)}${t("м", "m")} ${secsAgo % 60}${t("с", "s")}`
            : `-${secsAgo}${t("с", "s")}`;
        tip.textContent = `${timeStr}  ·  ↓ ${fmtSpeed(dl)}  ·  ↑ ${fmtSpeed(ul)}`;
        tip.classList.remove("hidden");
        const tipW = tip.offsetWidth || 160;
        let tipLeft = x + 10;
        if (tipLeft + tipW > w - padR - 2) {
          tipLeft = x - tipW - 10;
        }
        tipLeft = Math.max(padL + 4, Math.min(tipLeft, w - padR - tipW - 2));
        tip.style.left = `${Math.round(tipLeft)}px`;
        return;
      }
    }
    tip.classList.add("hidden");
  }

  // =========================================================================
  // Bottom Status Bar
  // =========================================================================
  function renderStatusBar() {
    const snap = state.snapshot;
    const set = state.settings;
    const dot = document.getElementById("sbStatusDot");
    const stText = document.getElementById("sbStatusText");

    if (snap.startup_error) {
      dot.className = "status-dot error";
      stText.textContent = `${t("Ошибка", "Error")}: ${snap.startup_error}`;
      stText.title = stText.textContent;
    } else if (snap.ready) {
      dot.className = "status-dot online";
      stText.textContent = t("В сети", "Online");
      stText.title = "";
    } else {
      dot.className = "status-dot";
      stText.textContent = t("Запуск...", "Starting...");
      stText.title = "";
    }

    document.getElementById("sbDht").textContent = snap.dht_enabled
      ? `DHT: ${snap.dht_nodes}`
      : `DHT: ${t("выкл", "off")}`;
    const portWrap = document.getElementById("sbPort");
    const portDot = document.getElementById("sbPortDot");
    const portText = document.getElementById("sbPortText");
    if (portText) {
      portText.textContent = `${t("Порт", "Port")}: ${snap.listen_port || "—"}`;
    }
    if (portDot) {
      if (snap.port_forwarded === true && !snap.port_behind_cgnat) {
        portDot.className = "port-dot ok";
      } else if (snap.port_forwarded === false || snap.port_behind_cgnat) {
        portDot.className = "port-dot warn";
      } else {
        portDot.className = "port-dot";
      }
    }
    if (portWrap) {
      const pfStatus = lang() === "en"
        ? (snap.port_forward_status_en || snap.port_forward_status)
        : snap.port_forward_status;
      portWrap.title = pfStatus || `${t("Порт", "Port")}: ${snap.listen_port || "—"}`;
    }
    document.getElementById("sbPeers").textContent = `${t("Пиры", "Peers")}: ${snap.total_live_peers}`;
    document.getElementById("stDlSpeed").textContent = fmtSpeed(snap.total_download_bps);
    document.getElementById("stDlTotal").textContent = `(${fmtBytes(snap.session_downloaded)})`;
    document.getElementById("stUlSpeed").textContent = fmtSpeed(snap.total_upload_bps);
    document.getElementById("stUlTotal").textContent = `(${fmtBytes(snap.session_uploaded)})`;

    const limBtn = document.getElementById("btnSpeedLimit");
    const limLbl = document.getElementById("sbLimitLabel");
    const fmtLimPair = (dlKb, ulKb) => {
      const parts = [];
      if (dlKb > 0) parts.push(`↓ ${fmtSpeed(dlKb * 1000)}`);
      if (ulKb > 0) parts.push(`↑ ${fmtSpeed(ulKb * 1000)}`);
      return parts.join(" · ");
    };
    if (set.alt_speed_enabled) {
      limBtn.className = "sb-limit-btn alt";
      const pair = fmtLimPair(set.alt_download_limit_kib, set.alt_upload_limit_kib);
      limLbl.textContent = pair ? `${t("Альт.", "Alt")}: ${pair}` : `${t("Альт.", "Alt")}: ∞`;
    } else if (set.download_limit_kib > 0 || set.upload_limit_kib > 0) {
      limBtn.className = "sb-limit-btn active";
      limLbl.textContent = fmtLimPair(set.download_limit_kib, set.upload_limit_kib);
    } else {
      limBtn.className = "sb-limit-btn";
      limLbl.textContent = t("Лимит", "Limit");
    }

    document.querySelectorAll("#speedLimitPopup [data-limit-dl]").forEach((b) => {
      const k = Number(b.getAttribute("data-limit-dl"));
      b.classList.toggle("active", !set.alt_speed_enabled && set.download_limit_kib === k);
    });
    document.querySelectorAll("#speedLimitPopup [data-limit-ul]").forEach((b) => {
      const k = Number(b.getAttribute("data-limit-ul"));
      b.classList.toggle("active", !set.alt_speed_enabled && set.upload_limit_kib === k);
    });
    document.getElementById("altSpeedMenuLabel").textContent = set.alt_speed_enabled
      ? t("Отключить альтернативный лимит", "Disable alternative limits")
      : t("Альтернативный лимит", "Alternative speed limits");
  }

  // =========================================================================
  // Native Menu Bar (With Active View Checkmarks)
  // =========================================================================
  function syncViewMenuChecks() {
    const isTable = state.settings?.view_mode !== "cards";
    const showSb = state.settings?.show_sidebar !== false;
    const hasSel = state.selectedIds.size > 0;
    const selList = hasSel ? (state.snapshot?.torrents || []).filter((v) => state.selectedIds.has(v.id)) : [];
    const hasStopped = selList.some((v) => isTorrentStopped(v.state));
    const hasRunning = selList.some((v) => !isTorrentStopped(v.state));
    document.getElementById("mbViewTable")?.classList.toggle("active", isTable);
    document.getElementById("mbViewCards")?.classList.toggle("active", !isTable);
    document.getElementById("mbToggleSidebar")?.classList.toggle("active", showSb);
    document.getElementById("mbToggleDrawer")?.classList.toggle("active", state.drawerExpanded);
    const rBtn = document.getElementById("mbResumeSel");
    const pBtn = document.getElementById("mbPauseSel");
    const dBtn = document.getElementById("mbDeleteSel");
    if (rBtn) rBtn.disabled = !hasStopped;
    if (pBtn) pBtn.disabled = !hasRunning;
    if (dBtn) dBtn.disabled = !hasSel;
  }

  function clearMenuKbdHighlight(menuEl) {
    if (!menuEl) return;
    menuEl.querySelectorAll(".menu-item.kbd-active").forEach((el) => el.classList.remove("kbd-active"));
  }

  function getActiveKeyboardMenu() {
    const ctx = document.getElementById("contextMenu");
    if (ctx && !ctx.classList.contains("hidden")) return { el: ctx, isMenubar: false };
    if (state.openMenubarKey) {
      const m = document.querySelector(`.mb-item[data-mb="${state.openMenubarKey}"] .mb-menu`);
      if (m && !m.classList.contains("hidden")) return { el: m, isMenubar: true };
    }
    return null;
  }

  function handleMenuKeydown(e) {
    const active = getActiveKeyboardMenu();
    if (!active) return false;
    const items = Array.from(active.el.querySelectorAll(".menu-item:not(:disabled)"));
    if (active.isMenubar && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      const mbItems = Array.from(document.querySelectorAll(".mb-item"));
      const curIdx = mbItems.findIndex((el) => el.getAttribute("data-mb") === state.openMenubarKey);
      if (curIdx >= 0 && mbItems.length > 1) {
        const nextIdx = (curIdx + (e.key === "ArrowRight" ? 1 : -1) + mbItems.length) % mbItems.length;
        openMenubarItem(mbItems[nextIdx]);
      }
      return true;
    }
    if (items.length === 0) return false;
    if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Home" || e.key === "End") {
      e.preventDefault();
      let idx = state.activeMenuKbdIndex;
      if (e.key === "Home") idx = 0;
      else if (e.key === "End") idx = items.length - 1;
      else if (e.key === "ArrowDown") idx = idx < 0 ? 0 : (idx + 1) % items.length;
      else idx = idx < 0 ? items.length - 1 : (idx - 1 + items.length) % items.length;
      state.activeMenuKbdIndex = idx;
      clearMenuKbdHighlight(active.el);
      items[idx].classList.add("kbd-active");
      items[idx].scrollIntoView({ block: "nearest" });
      return true;
    }
    if ((e.key === "Enter" || e.key === " ") && state.activeMenuKbdIndex >= 0 && state.activeMenuKbdIndex < items.length) {
      e.preventDefault();
      items[state.activeMenuKbdIndex].click();
      return true;
    }
    return false;
  }

  function closePopovers() {
    document.querySelectorAll(".popover-menu").forEach((p) => p.classList.add("hidden"));
  }

  function closeMenubar() {
    state.openMenubarKey = null;
    state.activeMenuKbdIndex = -1;
    document.querySelectorAll(".mb-item").forEach((el) => {
      el.classList.remove("open");
      const m = el.querySelector(".mb-menu");
      clearMenuKbdHighlight(m);
      m.classList.add("hidden");
      m.classList.remove("align-right");
    });
  }

  function openMenubarItem(itemEl) {
    closeMenubar();
    closeContextMenu();
    closePopovers();
    syncViewMenuChecks();
    state.openMenubarKey = itemEl.getAttribute("data-mb");
    state.activeMenuKbdIndex = -1;
    itemEl.classList.add("open");
    const menu = itemEl.querySelector(".mb-menu");
    menu.classList.remove("align-right");
    menu.classList.remove("hidden");
    const rect = menu.getBoundingClientRect();
    if (rect.right > window.innerWidth - 6) {
      menu.classList.add("align-right");
    }
  }

  // =========================================================================
  // Context Menu
  // =========================================================================
  function closeContextMenu() {
    const cm = document.getElementById("contextMenu");
    clearMenuKbdHighlight(cm);
    cm.classList.add("hidden");
    state.activeMenuKbdIndex = -1;
  }

  function openContextMenu(x, y, tid) {
    const item = (state.snapshot?.torrents || []).find((v) => v.id === tid);
    if (!item) return;
    closeMenubar();
    closePopovers();
    const menu = document.getElementById("contextMenu");
    const cats = state.settings?.categories || [];
    const selList = (state.snapshot?.torrents || []).filter((v) => state.selectedIds.has(v.id));
    const missingIds = selList.filter((v) => v.state === "missing").map((v) => v.id);
    const hasMissing = missingIds.length > 0;
    const hasStopped = selList.some((v) => isTorrentStopped(v.state));
    const hasRunning = selList.some((v) => !isTorrentStopped(v.state));
    const multi = selList.length > 1;

    menu.innerHTML = `
      <div class="menu-title">${multi ? `${t("Выбрано", "Selected")}: ${selList.length}` : escHtml(item.name)}</div>
      <div class="menu-sep"></div>
      ${hasStopped ? `<button class="menu-item" data-cm="resume">${svgIcon("play")}<span>${t("Возобновить", "Resume")}</span></button>` : ""}
      ${hasRunning ? `<button class="menu-item" data-cm="pause">${svgIcon("pause")}<span>${t("Приостановить", "Pause")}</span></button>` : ""}
      ${hasMissing ? `<button class="menu-item" data-cm="redownload">${svgIcon("arrow-down")}<span>${t("Скачать заново", "Re-download")}${multi && missingIds.length < selList.length ? ` (${missingIds.length})` : ""}</span></button>` : ""}
      ${hasRunning ? `<button class="menu-item" data-cm="reannounce">${svgIcon("refresh-cw")}<span>${t("Обновить трекеры / пиров", "Reannounce / refresh peers")}</span></button>` : ""}
      ${!multi && item.primary_media_file ? `<button class="menu-item" data-cm="stream">${svgIcon("play-circle")}<span>${t("Воспроизвести (Стрим)", "Stream media")}</span></button>` : ""}
      ${!multi ? `<button class="menu-item" data-cm="folder">${svgIcon("folder-open")}<span>${t("Открыть папку", "Open folder")}</span></button>` : ""}
      ${
        !multi
          ? `<button class="menu-item" data-cm="show_files">${svgIcon("file")}<span>${t("Файлы...", "Files...")}</span></button>
             <button class="menu-item" data-cm="show_general">${svgIcon("info")}<span>${t("Подробнее", "Details")}</span></button>`
          : ""
      }
      <div class="menu-sep"></div>
      ${
        !multi
          ? `<button class="menu-item" data-cm="copy_magnet">${svgIcon("magnet")}<span>${t("Копировать Magnet", "Copy Magnet")}</span></button>
             <button class="menu-item" data-cm="copy_hash">${svgIcon("copy")}<span>${t("Копировать Info-Hash", "Copy Info-Hash")}</span></button>
             <div class="menu-sep"></div>`
          : ""
      }
      <div class="menu-title">${t("Категория", "Category")}</div>
      <button class="menu-item" data-cm-cat="">${svgIcon("tag")}<span>${t("Без категории", "None")}</span></button>
      ${cats.map((c) => `<button class="menu-item" data-cm-cat="${escHtml(c)}">${svgIcon("tag")}<span>${escHtml(displayCategory(c))}</span></button>`).join("")}
      <div class="menu-sep"></div>
      <button class="menu-item red" data-cm="delete">${svgIcon("trash-2", "red")}<span>${t("Удалить...", "Delete...")}</span></button>`;

    menu.classList.remove("hidden");
    state.activeMenuKbdIndex = -1;
    const mw = menu.offsetWidth, mh = menu.offsetHeight;
    menu.style.left = `${Math.max(6, Math.min(x, window.innerWidth - mw - 8))}px`;
    menu.style.top = `${Math.max(6, Math.min(y, window.innerHeight - mh - 8))}px`;

    const ids = selList.map((v) => v.id);
    const hashes = selList.map((v) => v.info_hash);

    menu.querySelectorAll("[data-cm]").forEach((btn) => {
      btn.onclick = () => {
        const act = btn.getAttribute("data-cm");
        closeContextMenu();
        if (act === "resume") {
          apiPost("/api/torrents/action", { action: "resume", ids }).then((r) => {
            if (r && !r.ok && r.error) toast(r.error, "warn");
            pollState(true);
          });
        }
        else if (act === "pause") {
          apiPost("/api/torrents/action", { action: "pause", ids }).then((r) => {
            if (r && !r.ok && r.error) toast(r.error, "warn");
            pollState(true);
          });
        }
        else if (act === "redownload") {
          if (missingIds.length > 0) {
            apiPost("/api/torrents/action", { action: "redownload", ids: missingIds }).then((r) => {
              if (r?.ok) toast(t("Повторная загрузка запущена", "Re-download started"), "ok");
              else if (r?.error) toast(r.error, "err");
              pollState(true);
            });
          }
        }
        else if (act === "reannounce") {
          apiPost("/api/torrents/action", { action: "reannounce", ids }).then((r) => {
            if (r?.ok) toast(t("Анонс трекеров и DHT обновлён", "Trackers & DHT reannounced"), "ok");
            else if (r?.error) toast(r.error, "err");
            pollState(true);
          });
        }
        else if (act === "folder") openTorrentFolder(item.id);
        else if (act === "show_files") {
          state.drawerTab = "files";
          state.drawerExpanded = true;
          saveUiPrefs();
          renderDrawer();
          pollState(true);
        } else if (act === "show_general") {
          state.drawerTab = "general";
          state.drawerExpanded = true;
          saveUiPrefs();
          renderDrawer();
          pollState(true);
        } else if (act === "copy_magnet") copyText(item.magnet_uri, t("Magnet-ссылка скопирована", "Magnet link copied"));
        else if (act === "copy_hash") copyText(item.info_hash, t("Info-Hash скопирован", "Info-Hash copied"));
        else if (act === "delete") requestDelete(selList);
        else if (act === "stream" && item.primary_media_file) openStreamPlayer(item.id, item.primary_media_file[0], item.primary_media_file[1]);
      };
    });
    menu.querySelectorAll("[data-cm-cat]").forEach((btn) => {
      btn.onclick = () => {
        const category = btn.getAttribute("data-cm-cat");
        closeContextMenu();
        apiPost("/api/torrents/action", { action: "set_category", hashes, category }).then(() => pollState(true));
      };
    });
  }

  // =========================================================================
  // Custom Select Dropdown Component
  // =========================================================================
  let activeCustomDropdown = null;

  function closeCustomSelect() {
    if (activeCustomDropdown) {
      activeCustomDropdown.menu.remove();
      activeCustomDropdown.trigger.classList.remove("open");
      activeCustomDropdown = null;
    }
  }

  function enhanceSelect(selectEl) {
    if (!selectEl || selectEl._csTrigger) return;
    selectEl.classList.add("cs-native");
    selectEl.tabIndex = -1;

    const trigger = document.createElement("button");
    trigger.type = "button";
    trigger.className = "cs-trigger";
    trigger.innerHTML = `<span class="cs-trigger-label"></span>${svgIcon("chevron-down", "cs-chevron")}`;
    selectEl.insertAdjacentElement("afterend", trigger);
    selectEl._csTrigger = trigger;

    const syncLabel = () => {
      const opt = selectEl.options[selectEl.selectedIndex];
      trigger.querySelector(".cs-trigger-label").textContent = opt ? opt.textContent : "";
    };
    selectEl._csSync = syncLabel;
    syncLabel();

    const openMenu = () => {
      const isSame = activeCustomDropdown && activeCustomDropdown.select === selectEl;
      closeCustomSelect();
      if (isSame) return;

      const menu = document.createElement("div");
      menu.className = "cs-dropdown";
      const opts = Array.from(selectEl.options);
      menu.innerHTML = opts
        .map((opt, idx) => `<button type="button" class="cs-option ${idx === selectEl.selectedIndex ? "selected" : ""}" data-cs-idx="${idx}">
          <span>${escHtml(opt.textContent)}</span>
          ${svgIcon("check", "cs-option-check")}
        </button>`)
        .join("");

      document.body.appendChild(menu);

      const tr = trigger.getBoundingClientRect();
      const mh = Math.min(230, menu.scrollHeight + 2);
      const openUp = (window.innerHeight - tr.bottom - 10) < mh && tr.top > mh + 10;

      menu.style.width = `${tr.width}px`;
      menu.style.left = `${Math.max(8, Math.min(tr.left, window.innerWidth - tr.width - 8))}px`;
      if (openUp) menu.style.bottom = `${window.innerHeight - tr.top + 4}px`;
      else menu.style.top = `${tr.bottom + 4}px`;

      trigger.classList.add("open");
      activeCustomDropdown = { select: selectEl, trigger, menu, focusIdx: selectEl.selectedIndex };

      const selItem = menu.querySelector(".cs-option.selected");
      if (selItem) selItem.scrollIntoView({ block: "nearest" });

      menu.querySelectorAll(".cs-option").forEach((btn) => {
        btn.onclick = (e) => {
          e.stopPropagation();
          selectEl.selectedIndex = Number(btn.getAttribute("data-cs-idx"));
          syncLabel();
          selectEl.dispatchEvent(new Event("change", { bubbles: true }));
          closeCustomSelect();
          trigger.focus();
        };
      });
    };

    trigger.onclick = (e) => { e.stopPropagation(); openMenu(); };
    trigger.onkeydown = (e) => {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        if (!activeCustomDropdown || activeCustomDropdown.select !== selectEl) openMenu();
        else {
          const count = selectEl.options.length;
          activeCustomDropdown.focusIdx = (activeCustomDropdown.focusIdx + (e.key === "ArrowDown" ? 1 : -1) + count) % count;
          activeCustomDropdown.menu.querySelectorAll(".cs-option").forEach((el, i) => {
            el.classList.toggle("focused", i === activeCustomDropdown.focusIdx);
            if (i === activeCustomDropdown.focusIdx) el.scrollIntoView({ block: "nearest" });
          });
        }
      } else if (e.key === "Enter" || e.key === " ") {
        if (activeCustomDropdown && activeCustomDropdown.select === selectEl) {
          e.preventDefault();
          const idx = activeCustomDropdown.focusIdx;
          if (idx >= 0 && idx < selectEl.options.length) {
            selectEl.selectedIndex = idx;
            syncLabel();
            selectEl.dispatchEvent(new Event("change", { bubbles: true }));
          }
          closeCustomSelect();
        } else {
          e.preventDefault();
          openMenu();
        }
      } else if (e.key === "Escape") {
        if (activeCustomDropdown) {
          e.preventDefault();
          e.stopPropagation();
          closeCustomSelect();
        }
      } else if (e.key === "Tab") {
        if (activeCustomDropdown) {
          closeCustomSelect();
        }
      }
    };
  }

  function syncCustomSelect(el) { if (el && el._csSync) el._csSync(); }

  function initAllCustomSelects() {
    document.querySelectorAll("select").forEach(enhanceSelect);
    document.querySelectorAll("#speedLimitPopup [data-limit-dl], #speedLimitPopup [data-limit-ul]").forEach((btn) => {
      if (!btn.querySelector(".menu-check")) btn.insertAdjacentHTML("beforeend", svgIcon("check", "menu-check"));
    });
  }

  // =========================================================================
  // Folder Subfolder Path Preview & Recent Directories
  // =========================================================================
  function sanitizeFolderClient(raw, stripExt) {
    let name = String(raw || "").trim();
    if (stripExt) {
      const dot = name.lastIndexOf(".");
      if (dot > 0) {
        const ext = name.slice(dot + 1);
        if (ext.length > 0 && ext.length <= 6 && /^[a-z0-9]+$/i.test(ext)) name = name.slice(0, dot);
      }
    }
    name = name.replace(/[<>:"/\\|?*\x00-\x1f]/g, "_").trim().replace(/[. ]+$/, "");
    if (!name || name === "." || name === "..") return "";
    return name;
  }

  function joinWinPath(base, sub) {
    let b = String(base || "").trim();
    if (!b) return sub || "";
    if (/^[a-zA-Z]:$/.test(b)) b += "\\";
    if (!sub) return b;
    const normBase = b.replace(/[\\/]+$/, "");
    const lastSeg = normBase.split(/[\\/]/).pop() || "";
    if (lastSeg.toLowerCase() === sub.toLowerCase()) return b;
    const sep = b.includes("/") && !b.includes("\\") ? "/" : "\\";
    return b.endsWith("\\") || b.endsWith("/") ? `${b}${sub}` : `${b}${sep}${sub}`;
  }

  function syncRecentDirChipActive(containerId, dirVal) {
    const el = document.getElementById(containerId);
    if (!el) return;
    const cur = String(dirVal || "").trim().toLowerCase();
    el.querySelectorAll("[data-rdir]").forEach((b) => {
      b.classList.toggle("active", (b.getAttribute("data-rdir") || "").toLowerCase() === cur);
    });
  }

  function renderRecentDirChips(containerId, inputId, onPick) {
    const el = document.getElementById(containerId);
    const input = document.getElementById(inputId);
    if (!el || !input) return;

    const dirs = [];
    const seen = new Set();
    const pushDir = (d) => {
      const clean = String(d || "").trim();
      if (!clean) return;
      const k = clean.toLowerCase();
      if (!seen.has(k)) {
        seen.add(k);
        dirs.push(clean);
      }
    };
    pushDir(state.settings?.download_dir);
    for (const r of state.settings?.recent_dirs || []) pushDir(r);

    if (dirs.length <= 1) {
      el.classList.add("hidden");
      el.innerHTML = "";
      return;
    }

    const cur = input.value.trim().toLowerCase();
    el.innerHTML = dirs
      .slice(0, 5)
      .map((d) => `<button type="button" class="recent-chip ${d.toLowerCase() === cur ? "active" : ""}" data-rdir="${escHtml(d)}" title="${escHtml(d)}">${escHtml(d)}</button>`)
      .join("");
    el.classList.remove("hidden");

    el.querySelectorAll("[data-rdir]").forEach((btn) => {
      btn.onclick = () => {
        const picked = btn.getAttribute("data-rdir");
        input.value = picked;
        el.querySelectorAll("[data-rdir]").forEach((b) => b.classList.toggle("active", b === btn));
        onPick(picked);
      };
    });
  }

  function updateAddTorrentPathPreview() {
    const el = document.getElementById("atFinalPath");
    const meta = state.addTorrentMeta;
    const base = document.getElementById("atFolder").value.trim();
    const createSub = document.getElementById("atCreateSubfolder").checked;
    if (!meta || !base) { el.classList.add("hidden"); return; }
    const isSingleFile = meta.is_multi_file === undefined ? meta.files.length === 1 : !meta.is_multi_file;
    const sub = createSub ? sanitizeFolderClient(meta.name, isSingleFile) : "";
    const finalPath = joinWinPath(base, sub);
    el.innerHTML = `${svgIcon("folder")}<span>${t("Путь:", "Path:")} <strong>${escHtml(finalPath)}</strong></span>`;
    el.title = finalPath;
    el.classList.remove("hidden");
  }

  function updateAddMagnetPathPreview() {
    const el = document.getElementById("amFinalPath");
    const base = document.getElementById("amFolder").value.trim();
    const createSub = document.getElementById("amCreateSubfolder").checked;
    const firstLine = (document.getElementById("amUris").value || "").split(/\r?\n/).map((s) => s.trim()).find(Boolean) || "";
    if (!base) { el.classList.add("hidden"); return; }
    let sub = "";
    if (createSub && firstLine) {
      const dn = extractMagnetName(firstLine);
      sub = (dn && dn !== "magnet link" && !dn.startsWith("btih:")) ? sanitizeFolderClient(dn, false) : t("<Название торрента>", "<Torrent name>");
    }
    const finalPath = joinWinPath(base, sub);
    el.innerHTML = `${svgIcon("folder")}<span>${t("Путь:", "Path:")} <strong>${escHtml(finalPath)}</strong></span>`;
    el.title = finalPath;
    el.classList.remove("hidden");
  }

  // =========================================================================
  // Modals (With Theme Rollback & Multi-File Queue)
  // =========================================================================
  function closeAllModals(skipQueue = false, opts = {}) {
    closeCustomSelect();
    closePopovers();
    blurFocusedButton();
    if (state.modalQueueTimer) {
      clearTimeout(state.modalQueueTimer);
      state.modalQueueTimer = null;
    }
    // Free unsubmitted staged .torrent bytes when Add Torrent dialog is dismissed
    if (state.activeModalId === "modalAddTorrent" && state.addTorrentToken) {
      const tok = state.addTorrentToken;
      state.addTorrentToken = null;
      state.addTorrentMeta = null;
      apiPost("/api/torrents/discard-staged", { token: tok }).catch(() => {});
    }
    // Flush any pending debounced Settings auto-save when closing the Settings modal
    if (state.activeModalId === "modalSettings" && state.settings) {
      if (state.scalePreviewTimer) {
        clearTimeout(state.scalePreviewTimer);
        state.scalePreviewTimer = null;
      }
      if (!opts.skipFlush && typeof window.__flushSettingsAutoSave === "function") {
        window.__flushSettingsAutoSave();
      }
      state.previewLang = null;
      state.previewThemePref = null;
    }
    const prevFocus = !skipQueue ? state.lastFocusedBeforeModal : null;
    if (!skipQueue) state.lastFocusedBeforeModal = null;
    state.activeModalId = null;
    document.getElementById("modalBackdrop").classList.add("hidden");
    document.querySelectorAll(".modal").forEach((m) => m.classList.add("hidden"));
    const vid = document.getElementById("streamVideo");
    if (vid) {
      vid.onerror = null;
      vid.pause();
      vid.removeAttribute("src");
      vid.load();
    }

    if (!skipQueue && state.modalQueue.length > 0) {
      const next = state.modalQueue.shift();
      state.modalQueueTimer = setTimeout(() => {
        state.modalQueueTimer = null;
        openQueuedEvent(next);
      }, 40);
    } else if (prevFocus && typeof prevFocus.focus === "function" && document.contains(prevFocus)) {
      try { prevFocus.focus(); } catch (_) {}
    }
  }

  function getFocusableIn(container) {
    if (!container) return [];
    const sel = 'button:not([disabled]):not(.hidden), input:not([disabled]):not([type="hidden"]), textarea:not([disabled]), select:not([disabled]):not(.cs-native), [tabindex]:not([tabindex="-1"])';
    return Array.from(container.querySelectorAll(sel)).filter((el) => el.offsetParent !== null);
  }

  function showModal(id) {
    if (state.modalQueueTimer) {
      clearTimeout(state.modalQueueTimer);
      state.modalQueueTimer = null;
    }
    if (!state.activeModalId && document.activeElement && document.activeElement !== document.body) {
      state.lastFocusedBeforeModal = document.activeElement;
    }
    closeAllModals(true);
    closeContextMenu();
    closeMenubar();
    closePopovers();
    state.activeModalId = id;
    document.getElementById("modalBackdrop").classList.remove("hidden");
    const modalEl = document.getElementById(id);
    modalEl.classList.remove("hidden");
    const focusables = getFocusableIn(modalEl);
    const preferred = focusables.find((el) => !el.classList.contains("modal-close")) || focusables[0];
    if (preferred) {
      setTimeout(() => {
        if (state.activeModalId === id && !modalEl.contains(document.activeElement)) {
          try { preferred.focus(); } catch (_) {}
        }
      }, 15);
    }
  }

  function populateCategorySelect(selId) {
    const el = document.getElementById(selId);
    const cats = state.settings?.categories || [];
    el.innerHTML = `<option value="">${t("Без категории", "None")}</option>` +
      cats.map((c) => `<option value="${escHtml(c)}">${escHtml(displayCategory(c))}</option>`).join("");
    syncCustomSelect(el);
  }

  let diskHintTimers = {};
  let diskHintSeq = {};
  function scheduleDiskHint(folderPath, hintElId, neededBytes = 0) {
    if (diskHintTimers[hintElId]) clearTimeout(diskHintTimers[hintElId]);
    diskHintTimers[hintElId] = setTimeout(() => updateDiskHint(folderPath, hintElId, neededBytes), 180);
  }

  async function updateDiskHint(folderPath, hintElId, neededBytes = 0) {
    const el = document.getElementById(hintElId);
    const warnEl = hintElId === "atDiskHint" ? document.getElementById("atDiskWarn") : null;
    const seq = (diskHintSeq[hintElId] || 0) + 1;
    diskHintSeq[hintElId] = seq;
    if (!folderPath) {
      el.textContent = "";
      warnEl?.classList.add("hidden");
      return;
    }
    try {
      const res = await apiGet(`/api/disk-space?path=${encodeURIComponent(folderPath)}`);
      if (diskHintSeq[hintElId] !== seq) return;
      if (res.total_bytes > 0) {
        const enough = neededBytes === 0 || res.free_bytes >= neededBytes;
        el.textContent = enough
          ? `${t("Свободно", "Free")}: ${fmtBytes(res.free_bytes)}`
          : `${t("Недостаточно места! Свободно", "Low space! Free")}: ${fmtBytes(res.free_bytes)}`;
        el.className = `field-hint num ${neededBytes > 0 ? (enough ? "ok" : "err") : ""}`;
        if (warnEl) {
          if (!enough && neededBytes > 0) {
            const deficit = neededBytes - res.free_bytes;
            warnEl.textContent = t(
              `Недостаточно места на диске: требуется ${fmtBytes(neededBytes)}, свободно ${fmtBytes(res.free_bytes)} (не хватает ${fmtBytes(deficit)})`,
              `Not enough disk space: ${fmtBytes(neededBytes)} required, ${fmtBytes(res.free_bytes)} free (${fmtBytes(deficit)} short)`
            );
            warnEl.classList.remove("hidden");
          } else {
            warnEl.classList.add("hidden");
          }
        }
      } else {
        el.textContent = "";
        warnEl?.classList.add("hidden");
      }
    } catch (_) {
      if (diskHintSeq[hintElId] === seq) {
        el.textContent = "";
        warnEl?.classList.add("hidden");
      }
    }
  }

  async function withDialogLock(fn) {
    if (state.dialogOpen) return null;
    state.dialogOpen = true;
    try {
      return await fn();
    } finally {
      state.dialogOpen = false;
    }
  }

  async function pickAndOpenTorrent() {
    await withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-torrent");
      if (!res || res.cancelled) return;
      if (res.error) { toast(`${t("Ошибка", "Error")}: ${res.error}`, "err"); return; }
      openAddTorrentModal(res.token, res.meta);
    });
  }

  function openAddTorrentModal(token, meta) {
    // Open the modal BEFORE assigning the new token so closeAllModals() inside showModal()
    // discards any previous modal's staged token instead of clobbering the new one.
    showModal("modalAddTorrent");
    state.addTorrentToken = token;
    state.addTorrentMeta = meta;
    state.addTorrentSelected = new Map(meta.files.map((f) => [f.index, true]));
    state.addTorrentSearch = "";
    state.addTorrentSort = "name";
    state.addTorrentCollapsed = new Set();

    document.getElementById("atName").textContent = meta.name;
    document.getElementById("atMeta").textContent =
      `${t("Размер", "Size")}: ${fmtBytes(meta.total_size)}  ·  ${t("Файлов", "Files")}: ${meta.files.length}  ·  ${meta.info_hash.slice(0, 16)}`;

    const folder = state.settings?.download_dir || "";
    state.atFolderManual = false;
    document.getElementById("atFolder").value = folder;
    document.getElementById("atCreateSubfolder").checked = state.settings?.create_subfolder_default !== false;
    document.getElementById("atPaused").checked = !!state.settings?.start_paused_default;
    document.getElementById("atOverwrite").checked = state.settings?.overwrite_default !== false;
    document.getElementById("atFileSearch").value = "";
    const sortSel = document.getElementById("atFileSort");
    if (sortSel) { sortSel.value = "name"; syncCustomSelect(sortSel); }
    document.getElementById("atDiskWarn")?.classList.add("hidden");
    populateCategorySelect("atCategory");
    renderRecentDirChips("atRecentDirs", "atFolder", (picked) => {
      state.atFolderManual = true;
      updateDiskHint(picked, "atDiskHint", selectedAddTorrentBytes());
      updateAddTorrentPathPreview();
    });
    updateDiskHint(folder, "atDiskHint", meta.total_size);
    updateAddTorrentPathPreview();
    renderAddTorrentTree();
  }

  function selectedAddTorrentBytes() {
    if (!state.addTorrentMeta) return 0;
    return state.addTorrentMeta.files
      .filter((f) => state.addTorrentSelected.get(f.index))
      .reduce((s, f) => s + f.size, 0);
  }

  function renderAddTorrentTree() {
    const meta = state.addTorrentMeta;
    if (!meta) return;
    const files = meta.files.map((f) => ({ ...f, downloaded: 0, included: true, is_media: false }));
    const selFiles = files.filter((f) => state.addTorrentSelected.get(f.index));
    const selSize = selFiles.reduce((s, f) => s + f.size, 0);
    document.getElementById("atFilesSummary").textContent = `${t("Выбрано", "Selected")}: ${selFiles.length}/${files.length} (${fmtBytes(selSize)})`;
    document.getElementById("btnAtConfirm").disabled = selFiles.length === 0;
    scheduleDiskHint(document.getElementById("atFolder").value.trim(), "atDiskHint", selSize);

    const tree = buildFileTree(files, state.addTorrentSearch);
    const box = document.getElementById("atFileTree");
    const prevScroll = box.scrollTop;
    box.innerHTML = renderFileTreeNodes(tree, 0, {
      collapsedSet: state.addTorrentCollapsed,
      isChecked: (f) => !!state.addTorrentSelected.get(f.index),
      showProgress: false,
      sortMode: state.addTorrentSort || "name",
    });
    box.scrollTop = prevScroll;
    box.querySelectorAll('input[data-indet="1"]').forEach((cb) => { cb.indeterminate = true; });
    box.querySelectorAll("[data-ft-toggle]").forEach((btn) => {
      btn.onclick = () => {
        const p = btn.getAttribute("data-ft-toggle");
        if (state.addTorrentCollapsed.has(p)) state.addTorrentCollapsed.delete(p);
        else state.addTorrentCollapsed.add(p);
        renderAddTorrentTree();
      };
    });
    box.querySelectorAll("[data-ft-file]").forEach((cb) => {
      cb.onchange = () => { state.addTorrentSelected.set(Number(cb.getAttribute("data-ft-file")), cb.checked); renderAddTorrentTree(); };
    });
    box.querySelectorAll("[data-ft-folder]").forEach((cb) => {
      cb.onchange = () => {
        const prefix = cb.getAttribute("data-ft-folder") + "/";
        const q = (state.addTorrentSearch || "").trim().toLowerCase();
        meta.files.forEach((f) => {
          const norm = f.path.replace(/\\/g, "/");
          if (norm.startsWith(prefix) && (!q || f.path.toLowerCase().includes(q))) {
            state.addTorrentSelected.set(f.index, cb.checked);
          }
        });
        renderAddTorrentTree();
      };
    });
  }

  function isValidTorrentLine(line) {
    const s = String(line || "").trim();
    if (!s) return false;
    const low = s.toLowerCase();
    if (low.startsWith("magnet:?")) return !!extractInfoHash(s);
    if (low.startsWith("http://") || low.startsWith("https://")) {
      return s.length > 10 && !/\s/.test(s);
    }
    return /^[a-f0-9]{40}$/i.test(s) || /^[a-z2-7]{32}$/i.test(s);
  }

  function updateAddMagnetParseHint() {
    const el = document.getElementById("amParseHint");
    const ta = document.getElementById("amUris");
    if (!el || !ta) return;
    const lines = ta.value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
    if (lines.length === 0) {
      el.classList.add("hidden");
      el.textContent = "";
      return;
    }
    let valid = 0, invalid = 0;
    for (const ln of lines) {
      if (isValidTorrentLine(ln)) valid++;
      else invalid++;
    }
    if (invalid === 0) {
      el.textContent = t(`Распознано ссылок: ${valid}`, `Valid links: ${valid}`);
      el.className = "field-hint num ok";
    } else if (valid === 0) {
      el.textContent = t(`Некорректных строк: ${invalid}`, `Invalid lines: ${invalid}`);
      el.className = "field-hint num err";
    } else {
      el.textContent = t(`Ссылок: ${valid}, некорректных: ${invalid}`, `Valid: ${valid}, invalid: ${invalid}`);
      el.className = "field-hint num err";
    }
  }

  function openAddMagnetModal(prefill = "") {
    document.getElementById("amUris").value = prefill;
    const folder = state.settings?.download_dir || "";
    state.amFolderManual = false;
    document.getElementById("amFolder").value = folder;
    document.getElementById("amCreateSubfolder").checked = state.settings?.create_subfolder_default !== false;
    document.getElementById("amPaused").checked = !!state.settings?.start_paused_default;
    document.getElementById("amOverwrite").checked = state.settings?.overwrite_default !== false;
    populateCategorySelect("amCategory");
    renderRecentDirChips("amRecentDirs", "amFolder", (picked) => {
      state.amFolderManual = true;
      updateDiskHint(picked, "amDiskHint", 0);
      updateAddMagnetPathPreview();
    });
    updateDiskHint(folder, "amDiskHint", 0);
    updateAddMagnetPathPreview();
    updateAddMagnetParseHint();
    showModal("modalAddMagnet");
    setTimeout(() => document.getElementById("amUris").focus(), 30);
  }

  function suggestTorrentOutputPath(srcPath) {
    const trimmed = String(srcPath || "").trim();
    if (!trimmed) return "";
    const driveMatch = trimmed.match(/^([a-zA-Z]):[\\/]*$/);
    if (driveMatch) {
      const letter = driveMatch[1].toUpperCase();
      const fname = `drive_${letter}.torrent`;
      const dlDir = String(state.settings?.download_dir || "").trim();
      if (dlDir && !dlDir.toUpperCase().startsWith(`${letter}:`)) {
        return joinWinPath(dlDir, fname);
      }
      return `${letter}:\\${fname}`;
    }
    const clean = trimmed.replace(/[\\/]+$/, "");
    return `${clean}.torrent`;
  }

  const DEFAULT_PUBLIC_TRACKERS = [
    "udp://tracker.opentrackr.org:1337/announce",
    "http://tracker.opentrackr.org:1337/announce",
    "udp://open.demonii.com:1337/announce",
    "udp://open.stealth.si:80/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://explodie.org:6969/announce",
    "https://tracker.tamersunion.org:443/announce",
  ];
  const KNOWN_PUBLIC_TRACKER_HOSTS = new Set([
    "tracker.opentrackr.org",
    "open.demonii.com",
    "open.stealth.si",
    "tracker.torrent.eu.org",
    "explodie.org",
    "tracker.tamersunion.org",
    "tracker.openbittorrent.com",
    "exodus.desync.com",
    "tracker.cyberia.is",
    "tracker.moeking.me",
  ]);

  function isKnownPublicTracker(line) {
    const clean = String(line || "").trim().toLowerCase();
    if (!clean) return false;
    try {
      const u = new URL(clean);
      return KNOWN_PUBLIC_TRACKER_HOSTS.has(u.hostname.toLowerCase());
    } catch (_) {
      return DEFAULT_PUBLIC_TRACKERS.includes(clean);
    }
  }

  function updateCtPrivateHint() {
    const privEl = document.getElementById("ctPrivate");
    const trEl = document.getElementById("ctTrackers");
    const hintEl = document.getElementById("ctPrivateHint");
    if (!privEl || !trEl || !hintEl) return;

    const isPriv = privEl.checked;
    trEl.placeholder = isPriv
      ? t(
          "Вставьте персональный announce-URL вашего приватного трекера...",
          "Paste your private tracker announce URL..."
        )
      : "";

    if (!isPriv) {
      hintEl.classList.add("hidden");
      hintEl.classList.remove("warn");
      hintEl.innerHTML = "";
      trEl.classList.remove("is-warn");
      return;
    }

    const lines = trEl.value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
    const pubLines = lines.filter(isKnownPublicTracker);

    if (pubLines.length > 0) {
      trEl.classList.add("is-warn");
      hintEl.className = "ct-private-hint warn";
      hintEl.innerHTML = `<span>${t(
        `Обнаружены публичные трекеры (${pubLines.length}) в частном торренте — удалите их, чтобы не засветить раздачу.`,
        `Public trackers detected (${pubLines.length}) in a private torrent — remove them to avoid leaking the torrent.`
      )}</span><button type="button" id="btnCtStripPublic" class="btn btn-secondary btn-xs">${t("Убрать публичные", "Remove public")}</button>`;
      const stripBtn = document.getElementById("btnCtStripPublic");
      if (stripBtn) {
        stripBtn.onclick = () => {
          const kept = trEl.value
            .split(/\r?\n/)
            .map((s) => s.trim())
            .filter((s) => s && !isKnownPublicTracker(s));
          trEl.value = kept.join("\n");
          updateCtPrivateHint();
          trEl.focus();
        };
      }
      return;
    }

    trEl.classList.remove("is-warn");
    if (lines.length === 0) {
      hintEl.className = "ct-private-hint";
      hintEl.innerHTML = `<span>${t(
        "Частный торрент (BEP 27): DHT и PEX отключены. Укажите announce-URL вашего приватного трекера.",
        "Private torrent (BEP 27): DHT and PEX are disabled. Enter your private tracker announce URL."
      )}</span>`;
    } else {
      hintEl.className = "ct-private-hint";
      hintEl.innerHTML = `<span>${t(
        "Частный торрент (BEP 27): DHT, PEX и публичные трекеры отключены.",
        "Private torrent (BEP 27): DHT, PEX, and public trackers are disabled."
      )}</span>`;
    }
  }

  function openCreateTorrentModal() {
    if (!state.createRunning) {
      document.getElementById("ctProgressWrap").classList.add("hidden");
      document.getElementById("ctProgressFill").style.width = "0%";
      document.getElementById("ctProgressPct").textContent = "0%";
      document.getElementById("btnCtStart").disabled = false;
      document.getElementById("btnCtAbort").classList.add("hidden");
      const statusEl = document.getElementById("ctStatus");
      if (state.ctLastFinished) {
        statusEl.classList.remove("hidden", "ok", "err");
        if (state.ctLastFinished.error) {
          statusEl.classList.add("err");
          statusEl.textContent = state.ctLastFinished.error;
        } else {
          statusEl.classList.add("ok");
          statusEl.textContent = `Info-Hash: ${state.ctLastFinished.info_hash}`;
        }
      } else {
        statusEl.classList.add("hidden");
      }
      if (!document.getElementById("ctOutput").value.trim()) {
        state.ctOutputAuto = true;
      }
    }
    updateCtPrivateHint();
    showModal("modalCreate");
  }

  function requestDelete(items) {
    if (!items || items.length === 0) return;
    if (!state.settings?.confirm_delete) {
      apiPost("/api/torrents/action", {
        action: "delete",
        ids: items.map((x) => x.id),
        delete_files: false,
      }).then((res) => {
        if (res && !res.ok && res.error) toast(res.error, "err");
        pollState(true);
      });
      return;
    }
    state.deleteTargets = items;
    document.getElementById("delPrompt").textContent = items.length === 1
      ? t("Удалить выбранный торрент?", "Remove selected torrent?")
      : `${t("Выбрано торрентов", "Selected torrents")}: ${items.length}`;
    document.getElementById("delTargetName").textContent = items.length === 1
      ? items[0].name
      : items.map((x) => x.name).slice(0, 4).join(", ") + (items.length > 4 ? ` (+${items.length - 4})` : "");
    document.getElementById("delFilesCheck").checked = false;
    showModal("modalDelete");
  }

  function showStreamUnsupported(ext) {
    const vid = document.getElementById("streamVideo");
    const box = document.getElementById("streamUnsupported");
    if (vid) {
      vid.onerror = null;
      vid.pause();
      vid.removeAttribute("src");
      vid.classList.add("hidden");
    }
    const label = ext ? `${ext.toUpperCase()} ` : "";
    document.getElementById("streamUnsupportedTitle").textContent = t(
      `Формат ${label}не поддерживается встроенным плеером`,
      `Format ${label}not supported by built-in player`
    );
    document.getElementById("streamUnsupportedDesc").textContent = t(
      "Встроенный браузерный плеер воспроизводит MP4 (H.264/AAC), WebM и аудио. Для AVI, MKV и AC3 нажмите «Ссылка для VLC» и откройте её в VLC (Ctrl+N) или MPV — просмотр работает прямо во время загрузки.",
      "The built-in browser player supports MP4 (H.264/AAC), WebM, and audio. For AVI, MKV, or AC3, click 'Copy URL for VLC' and open it in VLC (Ctrl+N) or MPV — streaming works while downloading."
    );
    box?.classList.remove("hidden");
  }

  function openStreamPlayer(tid, fidx, fname) {
    const item = (state.snapshot?.torrents || []).find((x) => x.id === tid);
    const fileEntry = item?.files?.find((f) => f.index === fidx);
    const fileIncomplete = fileEntry ? fileEntry.downloaded < fileEntry.size : !item?.finished;
    if (item && (item.state === "paused" || item.state === "error") && fileIncomplete) {
      toast(
        t(
          "Торрент на паузе — возобновите загрузку, чтобы буферизация работала",
          "Torrent is paused — resume it so streaming can buffer"
        ),
        "warn"
      );
    }
    const base = fname.replace(/\\/g, "/").split("/").pop() || `file_${fidx}`;
    const dot = base.lastIndexOf(".");
    const ext = dot > 0 ? base.slice(dot).toLowerCase() : "";
    const relUrl = `/stream/${tid}/${fidx}/${encodeURIComponent(base)}`;
    state.currentStreamUrl = `${window.location.origin}${relUrl}`;
    document.getElementById("playerTitle").textContent = base;
    // Open modal BEFORE assigning vid.src because showModal() resets #streamVideo via closeAllModals().
    showModal("modalPlayer");
    const vid = document.getElementById("streamVideo");
    const box = document.getElementById("streamUnsupported");
    if ([".avi", ".wmv", ".ts", ".mkv"].includes(ext)) {
      showStreamUnsupported(ext);
      return;
    }
    box?.classList.add("hidden");
    vid.classList.remove("hidden");
    vid.onerror = () => {
      if (state.activeModalId === "modalPlayer" && vid.getAttribute("src")) {
        showStreamUnsupported(ext);
      }
    };
    vid.src = relUrl;
    vid.play().catch(() => {});
  }

  function clearPendingHotkeyScale() {
    if (state.hotkeyScaleTimer) {
      clearTimeout(state.hotkeyScaleTimer);
      state.hotkeyScaleTimer = null;
    }
    state.hotkeyScaleTarget = null;
  }

  function applyUiScale(rawScale) {
    const scale = Math.min(150, Math.max(75, Math.round(Number(rawScale) || 100)));
    document.documentElement.style.setProperty("--ui-scale", String(scale / 100));
    state.appliedUiScale = scale;
    redrawVisibleCanvases();
    scheduleMarqueeRefresh();
    return scale;
  }

  function syncUiScaleControls(rawScale) {
    const scale = Math.min(150, Math.max(75, Math.round(Number(rawScale) || 100)));
    const slider = document.getElementById("setUiScale");
    const badge = document.getElementById("setUiScaleValue");
    if (slider) slider.value = String(scale);
    if (badge) badge.textContent = `${scale}%`;
    document.querySelectorAll("#uiScalePresets .scale-chip").forEach((b) => {
      b.classList.toggle("active", Number(b.getAttribute("data-scale-pick")) === scale);
    });
    return scale;
  }

  function updateSpeedLimitHints() {
    const pairs = [
      ["setDlLimit", "hintSetDlLimit"],
      ["setUlLimit", "hintSetUlLimit"],
      ["setAltDlLimit", "hintSetAltDlLimit"],
      ["setAltUlLimit", "hintSetAltUlLimit"],
    ];
    for (const [inId, hintId] of pairs) {
      const inp = document.getElementById(inId);
      const hint = document.getElementById(hintId);
      if (!inp || !hint) continue;
      const kb = parseNonNegInt(inp.value, 0, 1000000);
      if (kb === 0) {
        hint.textContent = t("Без ограничений", "Unlimited");
        hint.title = "";
        hint.classList.add("muted");
      } else {
        const bps = kb * 1000;
        const mbps = ((bps * 8) / 1_000_000).toFixed(1);
        hint.textContent = `= ${fmtSpeed(bps)}`;
        hint.title = `= ${mbps} ${t("Мбит/с", "Mbps")}`;
        hint.classList.remove("muted");
      }
    }
  }

  function activateSettingsTab(tab) {
    document.querySelectorAll("#settingsNav .snav-item").forEach((b) => {
      const isActive = b.getAttribute("data-stab") === tab;
      b.classList.toggle("active", isActive);
      b.setAttribute("aria-selected", isActive ? "true" : "false");
    });
    document.querySelectorAll(".spane").forEach((p) => {
      p.classList.toggle("active", p.getAttribute("data-spane") === tab);
    });
  }

  function updateSettingsSubfolderHint() {
    const el = document.getElementById("setCreateSubfolderSub");
    const inp = document.getElementById("setDlDir");
    if (!el) return;
    let raw = (inp?.value || state.settings?.download_dir || "").trim();
    if (!raw) raw = "C:\\";
    else if (/^[a-zA-Z]:$/.test(raw)) raw += "\\";
    const sampleName = t("Название_торрента", "Torrent_Name");
    const example = joinWinPath(raw, sampleName);
    el.textContent = t(
      `При выборе ${raw} автоматически создастся папка ${example}`,
      `When selecting ${raw}, folder ${example} is created automatically`
    );
  }

  function openSettingsModal(initialTab = null) {
    const s = state.settings;
    if (!s) return;
    const pendingScale = state.hotkeyScaleTarget;
    clearPendingHotkeyScale();
    state.previewThemePref = s.theme;
    document.getElementById("setDlDir").value = s.download_dir || "";
    updateSettingsSubfolderHint();
    document.getElementById("setCreateSubfolder").checked = s.create_subfolder_default !== false;
    document.getElementById("setAutoTrackers").checked = !!s.auto_public_trackers;
    document.getElementById("setStartPaused").checked = !!s.start_paused_default;
    document.getElementById("setOverwrite").checked = !!s.overwrite_default;
    document.getElementById("setConfirmDelete").checked = !!s.confirm_delete;

    document.getElementById("setPortStart").value = s.listen_port_start;
    document.getElementById("setPortEnd").value = s.listen_port_end;
    document.getElementById("setDht").checked = !!s.enable_dht;
    document.getElementById("setUpnp").checked = !!s.enable_upnp;
    document.getElementById("setUtp").checked = !!s.enable_utp;
    document.getElementById("setLsd").checked = !!s.enable_lsd;
    document.getElementById("setIpv4Only").checked = !!s.ipv4_only;

    document.getElementById("setDlLimit").value = s.download_limit_kib ?? 0;
    document.getElementById("setUlLimit").value = s.upload_limit_kib ?? 0;
    document.getElementById("setAltDlLimit").value = s.alt_download_limit_kib ?? 500;
    document.getElementById("setAltUlLimit").value = s.alt_upload_limit_kib ?? 125;
    updateSpeedLimitHints();

    const langSel = document.getElementById("setLang");
    const viewSel = document.getElementById("setViewMode");
    const mqSel = document.getElementById("setMarqueeMode");
    langSel.value = s.language || "ru";
    viewSel.value = s.view_mode || "table";
    if (mqSel) {
      mqSel.value = s.marquee_mode || "hover";
      syncCustomSelect(mqSel);
    }
    syncCustomSelect(langSel);
    syncCustomSelect(viewSel);
    syncUiScaleControls(pendingScale ?? s.ui_scale ?? 100);
    document.getElementById("setClipboardWatch").checked = !!s.clipboard_magnet_watch;
    document.getElementById("setMinimizeToTray").checked = s.minimize_to_tray !== false;
    document.getElementById("setAutostart").checked = !!s.start_with_windows;

    document.querySelectorAll("#themeSwatchGrid .theme-card").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-theme-pick") === s.theme);
    });
    if (typeof initialTab === "string" && initialTab) {
      activateSettingsTab(initialTab);
    } else {
      const activeNav = document.querySelector("#settingsNav .snav-item.active");
      if (activeNav && activeNav.getAttribute("data-stab") === "about") {
        activateSettingsTab("downloads");
      }
    }
    showModal("modalSettings");
  }

  // =========================================================================
  // Event Wiring + Native Desktop Hardening
  // =========================================================================
  function wireEvents() {
    // Restore saved sidebar width and drawer height
    const sbEl = document.getElementById("sidebar");
    const drEl = document.getElementById("detailsDrawer");
    if (savedPrefs.sidebarWidth >= 170 && savedPrefs.sidebarWidth <= 320) {
      sbEl.style.width = `${savedPrefs.sidebarWidth}px`;
    }
    if (savedPrefs.drawerHeight >= 145 && savedPrefs.drawerHeight <= 520) {
      drEl.style.height = `${savedPrefs.drawerHeight}px`;
    }

    // Suppress default Edge/WebView2 browser context menu everywhere except editable inputs
    document.addEventListener("contextmenu", (e) => {
      const tag = (e.target.tagName || "").toLowerCase();
      if (tag === "input" || tag === "textarea") return;
      e.preventDefault();
    });

    // Click empty table/cards area to deselect torrents
    document.getElementById("transferViewport").addEventListener("click", (e) => {
      if (
        !e.target.closest("tr[data-tid]") &&
        !e.target.closest(".t-card") &&
        !e.target.closest("th") &&
        !e.target.closest("button")
      ) {
        clearSelection();
      }
    });

    // Visibility & Window Focus Hooks
    document.addEventListener("visibilitychange", () => {
      document.body.classList.toggle("doc-hidden", document.hidden);
      if (!document.hidden) {
        pollState(true);
        pollClipboard();
        scheduleMarqueeRefresh();
      }
    });
    if (typeof ResizeObserver !== "undefined") {
      const mqRo = new ResizeObserver(() => scheduleMarqueeRefresh());
      const tc = document.getElementById("tableContainer");
      const cc = document.getElementById("cardsContainer");
      if (tc) mqRo.observe(tc);
      if (cc) mqRo.observe(cc);
    }
    window.addEventListener("focus", () => {
      pollClipboard();
    });

    // Menu Bar Wiring
    document.querySelectorAll(".mb-item").forEach((item) => {
      const trig = item.querySelector(".mb-trigger");
      trig.onclick = (e) => {
        e.stopPropagation();
        if (state.openMenubarKey === item.getAttribute("data-mb")) closeMenubar();
        else openMenubarItem(item);
      };
      trig.onmouseenter = () => {
        if (state.openMenubarKey && state.openMenubarKey !== item.getAttribute("data-mb")) {
          openMenubarItem(item);
        }
      };
    });

    const patchQuickSettings = async (patch, afterApply = null) => {
      if (!state.settings) return;
      const next = { ...state.settings, ...patch };
      state.settingsMutationSeq += 1;
      const mySeq = state.settingsMutationSeq;
      state.settings = next;
      if (afterApply) afterApply(next);
      renderAll();
      try {
        const res = await apiPost("/api/settings", next);
        if (res && !res.ok && res.error) {
          toast(res.error, "err");
        }
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        if (state.settingsMutationSeq === mySeq) {
          pollState(true);
        }
      }
    };

    const openDataDir = async () => {
      try {
        const res = await apiPost("/api/system/open-data-dir");
        if (res && !res.ok && res.error) toast(res.error, "err");
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      }
    };

    document.querySelectorAll(".mb-menu [data-menu]").forEach((btn) => {
      btn.onclick = () => {
        if (btn.disabled) return;
        const act = btn.getAttribute("data-menu");
        closeMenubar();
        if (act === "add_torrent") pickAndOpenTorrent();
        else if (act === "add_magnet") openAddMagnetModal("");
        else if (act === "create_torrent") openCreateTorrentModal();
        else if (act === "quit_app") apiPost("/api/app/quit");
        else if (act === "resume_sel") {
          const ids = Array.from(state.selectedIds);
          if (ids.length) {
            apiPost("/api/torrents/action", { action: "resume", ids }).then((r) => {
              if (r && !r.ok && r.error) toast(r.error, "warn");
              pollState(true);
            });
          }
        } else if (act === "pause_sel") {
          const ids = Array.from(state.selectedIds);
          if (ids.length) {
            apiPost("/api/torrents/action", { action: "pause", ids }).then((r) => {
              if (r && !r.ok && r.error) toast(r.error, "err");
              pollState(true);
            });
          }
        } else if (act === "delete_sel") {
          requestDelete((state.snapshot?.torrents || []).filter((x) => state.selectedIds.has(x.id)));
        } else if (act === "resume_all") apiPost("/api/torrents/action", { action: "resume_all" }).then(() => pollState(true));
        else if (act === "pause_all") apiPost("/api/torrents/action", { action: "pause_all" }).then(() => pollState(true));
        else if (act === "view_table") patchQuickSettings({ view_mode: "table" });
        else if (act === "view_cards") patchQuickSettings({ view_mode: "cards" });
        else if (act === "toggle_sidebar" && state.settings) {
          patchQuickSettings({ show_sidebar: !state.settings.show_sidebar });
        } else if (act === "toggle_drawer") {
          state.drawerExpanded = !state.drawerExpanded;
          saveUiPrefs();
          renderDrawer();
          if (state.drawerExpanded) pollState(true);
        } else if (act === "toggle_lang" && state.settings) {
          const nextLang = state.settings.language === "ru" ? "en" : "ru";
          patchQuickSettings({ language: nextLang }, () => {
            state.lastLang = nextLang;
            state.previewLang = null;
            applyStaticI18n();
          });
        } else if (act === "settings") openSettingsModal("downloads");
        else if (act === "open_data_dir") openDataDir();
        else if (act === "about") openSettingsModal("about");
      };
    });

    // Toolbar
    document.getElementById("btnAddTorrent").onclick = pickAndOpenTorrent;
    document.getElementById("btnEmptyTorrent").onclick = pickAndOpenTorrent;
    document.getElementById("btnAddMagnet").onclick = () => openAddMagnetModal("");
    document.getElementById("btnEmptyMagnet").onclick = () => openAddMagnetModal("");
    document.getElementById("btnCreateTorrent").onclick = openCreateTorrentModal;
    document.getElementById("btnSettings").onclick = () => openSettingsModal();

    document.getElementById("btnResumeSel").onclick = () => {
      const ids = Array.from(state.selectedIds);
      if (ids.length) {
        apiPost("/api/torrents/action", { action: "resume", ids }).then((r) => {
          if (r && !r.ok && r.error) toast(r.error, "warn");
          pollState(true);
        });
      }
    };
    document.getElementById("btnPauseSel").onclick = () => {
      const ids = Array.from(state.selectedIds);
      if (ids.length) {
        apiPost("/api/torrents/action", { action: "pause", ids }).then((r) => {
          if (r && !r.ok && r.error) toast(r.error, "warn");
          pollState(true);
        });
      }
    };
    document.getElementById("btnFolderSel").onclick = () => {
      const sel = getSelectedTorrent();
      if (sel) openTorrentFolder(sel.id);
    };
    document.getElementById("btnDeleteSel").onclick = () => {
      requestDelete((state.snapshot?.torrents || []).filter((x) => state.selectedIds.has(x.id)));
    };

    // Search
    const searchInput = document.getElementById("searchInput");
    const clearSearch = document.getElementById("btnClearSearch");
    searchInput.oninput = () => {
      state.search = searchInput.value;
      clearSearch.classList.toggle("hidden", !state.search);
      renderMainList();
    };
    clearSearch.onclick = () => {
      searchInput.value = "";
      state.search = "";
      clearSearch.classList.add("hidden");
      renderMainList();
    };
    const resetAllFilters = () => {
      state.statusFilter = "all";
      state.categoryFilter = null;
      state.search = "";
      searchInput.value = "";
      clearSearch.classList.add("hidden");
      renderAll();
    };
    document.getElementById("btnResetFilters").onclick = resetAllFilters;
    document.getElementById("activeFilterChip").onclick = resetAllFilters;

    // Cards mode sorting controls
    document.getElementById("cardsSortSelect").onchange = (e) => {
      state.sortCol = e.target.value;
      saveUiPrefs();
      renderAll();
    };
    document.getElementById("btnCardsSortDir").onclick = () => {
      state.sortAsc = !state.sortAsc;
      saveUiPrefs();
      renderAll();
    };

    // View mode
    document.getElementById("btnViewTable").onclick = () => patchQuickSettings({ view_mode: "table" });
    document.getElementById("btnViewCards").onclick = () => patchQuickSettings({ view_mode: "cards" });

    // Speed limit popover (dual download + upload presets)
    document.getElementById("btnSpeedLimit").onclick = (e) => {
      e.stopPropagation();
      closeMenubar();
      closeContextMenu();
      document.getElementById("speedLimitPopup").classList.toggle("hidden");
    };
    document.querySelectorAll("#speedLimitPopup [data-limit-dl]").forEach((btn) => {
      btn.onclick = () => {
        const kb = Number(btn.getAttribute("data-limit-dl"));
        document.getElementById("speedLimitPopup").classList.add("hidden");
        apiPost("/api/speed-limit", { download_limit_kib: kb }).then(() => pollState(true));
      };
    });
    document.querySelectorAll("#speedLimitPopup [data-limit-ul]").forEach((btn) => {
      btn.onclick = () => {
        const kb = Number(btn.getAttribute("data-limit-ul"));
        document.getElementById("speedLimitPopup").classList.add("hidden");
        apiPost("/api/speed-limit", { upload_limit_kib: kb }).then(() => pollState(true));
      };
    });
    document.getElementById("btnToggleAltSpeed").onclick = () => {
      document.getElementById("speedLimitPopup").classList.add("hidden");
      apiPost("/api/speed-limit", { alt_speed_enabled: !state.settings?.alt_speed_enabled }).then(() => pollState(true));
    };

    // Clipboard banner
    document.getElementById("btnCbAdd").onclick = () => {
      const mag = state.detectedMagnet;
      state.dismissedMagnet = mag;
      hideClipboardBanner();
      if (mag) openAddMagnetModal(mag);
    };
    document.getElementById("btnCbDismiss").onclick = () => {
      state.dismissedMagnet = state.detectedMagnet;
      hideClipboardBanner();
    };

    // Category Add / Edit / Delete Modals
    document.getElementById("btnAddCatToggle").onclick = () => openCategoryModal(null);
    document.getElementById("btnCatModalBrowse").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-folder");
      if (res && res.path) document.getElementById("catModalDir").value = res.path;
    });
    const btnCatModalSave = document.getElementById("btnCatModalSave");
    btnCatModalSave.onclick = async () => {
      if (btnCatModalSave.disabled) return;
      const newName = document.getElementById("catModalName").value.trim();
      const defaultDir = document.getElementById("catModalDir").value.trim();
      if (!newName) {
        toast(t("Введите название категории", "Enter a category name"), "err");
        document.getElementById("catModalName").focus();
        return;
      }
      btnCatModalSave.disabled = true;
      try {
        const oldName = state.editingCategoryOldName;
        const payload = oldName
          ? { op: "update", old_name: oldName, new_name: newName, default_dir: defaultDir }
          : { op: "add", name: newName, default_dir: defaultDir };
        const res = await apiPost("/api/categories", payload);
        if (res && !res.ok && res.error) {
          toast(res.error, "err");
          return;
        }
        if (oldName && state.categoryFilter === oldName) {
          state.categoryFilter = newName;
        }
        closeAllModals();
        pollState(true);
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        btnCatModalSave.disabled = false;
      }
    };
    const btnDelCatConfirm = document.getElementById("btnDelCatConfirm");
    btnDelCatConfirm.onclick = async () => {
      const name = state.deleteCategoryTarget;
      if (!name || btnDelCatConfirm.disabled) return;
      btnDelCatConfirm.disabled = true;
      try {
        const res = await apiPost("/api/categories", { op: "remove", name });
        if (res && !res.ok) {
          toast(res.error || t("Ошибка удаления категории", "Failed to delete category"), "err");
          return;
        }
        if (state.categoryFilter === name) state.categoryFilter = null;
        state.deleteCategoryTarget = null;
        closeAllModals();
        pollState(true);
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        btnDelCatConfirm.disabled = false;
      }
    };

    // Drawer Tabs
    document.querySelectorAll("#drawerTabs .dtab").forEach((btn) => {
      btn.onclick = () => {
        const tab = btn.getAttribute("data-tab");
        if (state.drawerExpanded && state.drawerTab === tab) state.drawerExpanded = false;
        else { state.drawerTab = tab; state.drawerExpanded = true; }
        saveUiPrefs();
        renderDrawer();
        if (state.drawerExpanded) pollState(true);
      };
    });
    document.getElementById("btnToggleDrawer").onclick = () => {
      state.drawerExpanded = !state.drawerExpanded;
      saveUiPrefs();
      renderDrawer();
      if (state.drawerExpanded) pollState(true);
    };

    // Graph Scope Toggle
    document.querySelectorAll("#graphScopeGroup [data-graph-scope]").forEach((btn) => {
      btn.onclick = () => {
        if (btn.disabled) return;
        state.graphScope = btn.getAttribute("data-graph-scope");
        renderSpeedGraphPane();
      };
    });

    // Logs level filter, search & copy
    document.querySelectorAll("#logLevelFilters [data-log-level]").forEach((btn) => {
      btn.onclick = () => {
        state.logLevelFilter = btn.getAttribute("data-log-level");
        document.querySelectorAll("#logLevelFilters [data-log-level]").forEach((b) => {
          b.classList.toggle("active", b === btn);
        });
        renderLogsPane();
      };
    });
    document.getElementById("logSearchInput").oninput = (e) => {
      state.logSearch = e.target.value;
      renderLogsPane();
    };
    document.getElementById("btnCopyLogs").onclick = () => {
      const isEn = lang() === "en";
      const txt = getFilteredLogs()
        .map((l) => `[${l.timestamp}] [${l.level}] ${(isEn && l.message_en) ? l.message_en : l.message}`)
        .join("\n");
      copyText(txt, t("Журнал скопирован", "Logs copied"));
    };
    document.getElementById("btnClearLogs").onclick = () => apiPost("/api/logs/clear").then(() => pollState(true));

    // Graph hover
    const grCanvas = document.getElementById("speedGraphCanvas");
    grCanvas.onmousemove = (e) => {
      state.graphHoverX = e.clientX - grCanvas.getBoundingClientRect().left;
      renderSpeedGraphPane();
    };
    grCanvas.onmouseleave = () => { state.graphHoverX = null; renderSpeedGraphPane(); };

    // Modals close
    document.getElementById("modalBackdrop").onclick = () => closeAllModals();
    document.querySelectorAll(".modal-close").forEach((b) => (b.onclick = () => closeAllModals()));

    // Add Torrent modal
    document.getElementById("btnAtBrowse").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-folder");
      if (res && res.path) {
        state.atFolderManual = true;
        document.getElementById("atFolder").value = res.path;
        syncRecentDirChipActive("atRecentDirs", res.path);
        updateDiskHint(res.path, "atDiskHint", selectedAddTorrentBytes());
        updateAddTorrentPathPreview();
      }
    });
    document.getElementById("atFolder").oninput = () => {
      const val = document.getElementById("atFolder").value.trim();
      state.atFolderManual = true;
      syncRecentDirChipActive("atRecentDirs", val);
      updateAddTorrentPathPreview();
      scheduleDiskHint(val, "atDiskHint", selectedAddTorrentBytes());
    };
    document.getElementById("atCreateSubfolder").onchange = updateAddTorrentPathPreview;
    document.getElementById("atCategory").onchange = (e) => {
      const cat = e.target.value;
      const catDir = cat ? state.settings?.category_dirs?.[cat] : "";
      const targetDir = catDir || (!state.atFolderManual ? (state.settings?.download_dir || "") : "");
      if (targetDir) {
        document.getElementById("atFolder").value = targetDir;
        state.atFolderManual = false;
        syncRecentDirChipActive("atRecentDirs", targetDir);
        updateDiskHint(targetDir, "atDiskHint", selectedAddTorrentBytes());
        updateAddTorrentPathPreview();
      }
    };
    document.getElementById("atFileSort").onchange = (e) => {
      state.addTorrentSort = e.target.value || "name";
      renderAddTorrentTree();
    };
    document.getElementById("btnAtSelectAll").onclick = () => {
      const q = (state.addTorrentSearch || "").trim().toLowerCase();
      state.addTorrentMeta?.files.forEach((f) => {
        if (!q || f.path.toLowerCase().includes(q)) state.addTorrentSelected.set(f.index, true);
      });
      renderAddTorrentTree();
    };
    document.getElementById("btnAtSelectNone").onclick = () => {
      const q = (state.addTorrentSearch || "").trim().toLowerCase();
      state.addTorrentMeta?.files.forEach((f) => {
        if (!q || f.path.toLowerCase().includes(q)) state.addTorrentSelected.set(f.index, false);
      });
      renderAddTorrentTree();
    };
    document.getElementById("atFileSearch").oninput = (e) => { state.addTorrentSearch = e.target.value; renderAddTorrentTree(); };
    const btnAtConfirm = document.getElementById("btnAtConfirm");
    btnAtConfirm.onclick = async () => {
      if (!state.addTorrentToken || !state.addTorrentMeta || btnAtConfirm.disabled) return;
      const allSelected = state.addTorrentMeta.files.every((f) => state.addTorrentSelected.get(f.index));
      const onlyFiles = allSelected ? null : state.addTorrentMeta.files.filter((f) => state.addTorrentSelected.get(f.index)).map((f) => f.index);
      const token = state.addTorrentToken;
      const metaName = state.addTorrentMeta.name;
      const isSameModal = () => state.activeModalId === "modalAddTorrent" && state.addTorrentToken === token;
      btnAtConfirm.disabled = true;
      try {
        const res = await apiPost("/api/torrents/add-file", {
          token,
          output_folder: document.getElementById("atFolder").value.trim() || null,
          only_files: onlyFiles,
          paused: document.getElementById("atPaused").checked,
          overwrite: document.getElementById("atOverwrite").checked,
          create_subfolder: document.getElementById("atCreateSubfolder").checked,
          category: document.getElementById("atCategory").value,
        });
        if (res.ok) {
          toast(`${t("Добавлен торрент", "Added torrent")}: ${res.name || metaName}`, "ok");
          if (isSameModal()) {
            state.addTorrentToken = null;
            state.addTorrentMeta = null;
            closeAllModals();
          }
          pollState(true);
        } else if (res.duplicate) {
          toast(res.error || t("Торрент уже в списке", "Torrent already in list"), "warn");
          if (isSameModal()) {
            state.addTorrentToken = null;
            state.addTorrentMeta = null;
            closeAllModals();
          }
        } else if (res.pending) {
          toast(res.error || t("Добавление выполняется в фоне...", "Adding in background..."), "warn");
          if (isSameModal()) {
            state.addTorrentToken = null;
            state.addTorrentMeta = null;
            closeAllModals();
          }
        } else {
          toast(res.error || t("Ошибка добавления торрента", "Failed to add torrent"), "err");
        }
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        if (isSameModal()) {
          const hasSel = state.addTorrentMeta
            ? state.addTorrentMeta.files.some((f) => state.addTorrentSelected.get(f.index))
            : false;
          btnAtConfirm.disabled = !hasSel;
        }
      }
    };

    // Add Magnet modal
    document.getElementById("btnAmClear").onclick = () => {
      const ta = document.getElementById("amUris");
      ta.value = "";
      updateAddMagnetPathPreview();
      updateAddMagnetParseHint();
      ta.focus();
    };
    document.getElementById("btnAmPaste").onclick = async () => {
      let pasted = "";
      try {
        const res = await apiGet("/api/clipboard-paste");
        if (res.text) pasted = res.text;
      } catch (_) {}
      if (!pasted) {
        toast(t("В буфере нет ссылки или хеша", "No link or hash in clipboard"), "err");
        return;
      }
      const ta = document.getElementById("amUris");
      ta.value = ta.value.trim() ? `${ta.value.trim()}\n${pasted}` : pasted;
      updateAddMagnetPathPreview();
      updateAddMagnetParseHint();
      ta.focus();
    };
    document.getElementById("btnAmBrowse").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-folder");
      if (res && res.path) {
        state.amFolderManual = true;
        document.getElementById("amFolder").value = res.path;
        syncRecentDirChipActive("amRecentDirs", res.path);
        updateDiskHint(res.path, "amDiskHint", 0);
        updateAddMagnetPathPreview();
      }
    });
    document.getElementById("amFolder").oninput = () => {
      const val = document.getElementById("amFolder").value.trim();
      state.amFolderManual = true;
      syncRecentDirChipActive("amRecentDirs", val);
      updateAddMagnetPathPreview();
      scheduleDiskHint(val, "amDiskHint", 0);
    };
    document.getElementById("amUris").oninput = () => {
      updateAddMagnetPathPreview();
      updateAddMagnetParseHint();
    };
    document.getElementById("amCreateSubfolder").onchange = updateAddMagnetPathPreview;
    document.getElementById("amCategory").onchange = (e) => {
      const cat = e.target.value;
      const catDir = cat ? state.settings?.category_dirs?.[cat] : "";
      const targetDir = catDir || (!state.amFolderManual ? (state.settings?.download_dir || "") : "");
      if (targetDir) {
        document.getElementById("amFolder").value = targetDir;
        state.amFolderManual = false;
        syncRecentDirChipActive("amRecentDirs", targetDir);
        updateDiskHint(targetDir, "amDiskHint", 0);
        updateAddMagnetPathPreview();
      }
    };
    const btnAmConfirm = document.getElementById("btnAmConfirm");
    btnAmConfirm.onclick = async () => {
      if (btnAmConfirm.disabled) return;
      const uris = document.getElementById("amUris").value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
      if (uris.length === 0) {
        toast(t("Вставьте Magnet-ссылку, URL или Info-Hash", "Enter a Magnet link, URL, or Info-Hash"), "err");
        return;
      }
      btnAmConfirm.disabled = true;
      try {
        const res = await apiPost("/api/torrents/add-magnet", {
          uris,
          output_folder: document.getElementById("amFolder").value.trim() || null,
          paused: document.getElementById("amPaused").checked,
          overwrite: document.getElementById("amOverwrite").checked,
          create_subfolder: document.getElementById("amCreateSubfolder").checked,
          category: document.getElementById("amCategory").value,
        });
        if (res.ok) {
          const queued = res.queued ?? res.added ?? 1;
          const skipped = res.skipped || 0;
          if (skipped > 0) {
            toast(
              t(
                `Отправлено: ${queued}, пропущено некорректных: ${skipped}`,
                `Queued: ${queued}, skipped invalid: ${skipped}`
              ),
              "warn"
            );
          } else {
            toast(
              queued > 1
                ? `${t("Получение метаданных для ссылок", "Fetching metadata for links")}: ${queued}`
                : t("Получение метаданных торрента...", "Fetching torrent metadata..."),
              ""
            );
          }
          closeAllModals();
          pollState(true);
        } else {
          toast(res.error || t("Некорректная ссылка или Info-Hash", "Invalid Magnet link, URL, or Info-Hash"), "err");
        }
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        btnAmConfirm.disabled = false;
      }
    };

    // Delete modal
    const btnDelConfirm = document.getElementById("btnDelConfirm");
    btnDelConfirm.onclick = async () => {
      if (btnDelConfirm.disabled) return;
      const items = state.deleteTargets;
      btnDelConfirm.disabled = true;
      try {
        const res = await apiPost("/api/torrents/action", {
          action: "delete",
          ids: items.map((x) => x.id),
          delete_files: document.getElementById("delFilesCheck").checked,
        });
        if (res && !res.ok && res.error) {
          toast(res.error, "err");
        }
        closeAllModals();
        pollState(true);
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        btnDelConfirm.disabled = false;
      }
    };

    // Create Torrent modal
    const ctOutputEl = document.getElementById("ctOutput");
    const ctTrackersEl = document.getElementById("ctTrackers");
    const ctPrivateEl = document.getElementById("ctPrivate");
    ctOutputEl.oninput = () => {
      state.ctOutputAuto = !ctOutputEl.value.trim();
    };
    ctTrackersEl.oninput = updateCtPrivateHint;
    ctPrivateEl.onchange = () => {
      const lines = ctTrackersEl.value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
      if (ctPrivateEl.checked) {
        if (lines.length > 0 && lines.every(isKnownPublicTracker)) {
          state.ctSavedPublicTrackers = ctTrackersEl.value;
          ctTrackersEl.value = "";
        }
      } else if (lines.length === 0) {
        ctTrackersEl.value = state.ctSavedPublicTrackers || DEFAULT_PUBLIC_TRACKERS.join("\n");
      }
      updateCtPrivateHint();
    };
    document.getElementById("btnCtPickFile").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-file");
      if (res && res.path) {
        state.ctLastFinished = null;
        document.getElementById("ctSource").value = res.path;
        if (state.ctOutputAuto || !ctOutputEl.value.trim()) {
          ctOutputEl.value = suggestTorrentOutputPath(res.path);
          state.ctOutputAuto = true;
        }
      }
    });
    document.getElementById("btnCtPickFolder").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-folder");
      if (res && res.path) {
        state.ctLastFinished = null;
        document.getElementById("ctSource").value = res.path;
        if (state.ctOutputAuto || !ctOutputEl.value.trim()) {
          ctOutputEl.value = suggestTorrentOutputPath(res.path);
          state.ctOutputAuto = true;
        }
      }
    });
    document.getElementById("btnCtSaveAs").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/save-torrent");
      if (res && res.path) {
        ctOutputEl.value = res.path;
        state.ctOutputAuto = false;
      }
    });
    document.getElementById("btnCtAbort").onclick = () => apiPost("/api/create-torrent/cancel");
    const btnCtStart = document.getElementById("btnCtStart");
    btnCtStart.onclick = async () => {
      if (btnCtStart.disabled || state.createRunning) return;
      const source_path = document.getElementById("ctSource").value.trim();
      const output_path = ctOutputEl.value.trim();
      if (!source_path || !output_path) {
        toast(t("Укажите исходный путь и файл сохранения", "Select source path and output file"), "err");
        return;
      }
      const psVal = document.getElementById("ctPieceSize").value;
      const trackers = ctTrackersEl.value.split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
      const isPrivate = ctPrivateEl.checked;
      if (isPrivate && trackers.length === 0) {
        toast(
          t(
            "Для частного торрента укажите хотя бы один трекер (DHT/PEX отключены)",
            "Private torrents require at least one tracker (DHT/PEX are disabled)"
          ),
          "err"
        );
        ctTrackersEl.focus();
        return;
      }
      btnCtStart.disabled = true;
      let res;
      try {
        res = await apiPost("/api/create-torrent/start", {
          source_path,
          output_path,
          trackers,
          piece_size: psVal ? Number(psVal) : null,
          comment: document.getElementById("ctComment").value,
          private: isPrivate,
          seed_after: document.getElementById("ctSeed").checked,
        });
      } catch (_) {
        btnCtStart.disabled = false;
        toast(t("Ошибка сети", "Network error"), "err");
        return;
      }
      if (!res.ok) {
        btnCtStart.disabled = false;
        toast(res.error || "Error", "err");
        return;
      }
      state.createRunning = true;
      state.ctLastFinished = null;
      document.getElementById("ctProgressWrap").classList.remove("hidden");
      document.getElementById("ctStatus").classList.add("hidden");
      document.getElementById("btnCtAbort").classList.remove("hidden");
      if (state.createPolling) clearTimeout(state.createPolling);
      let consecutiveErrors = 0;
      const finishCreateJob = (errorMsg, infoHash) => {
        state.createRunning = false;
        document.getElementById("btnCtStart").disabled = false;
        document.getElementById("btnCtAbort").classList.add("hidden");
        const statusEl = document.getElementById("ctStatus");
        if (errorMsg || infoHash) {
          state.ctLastFinished = { error: errorMsg || null, info_hash: infoHash || null };
          statusEl.classList.remove("hidden", "ok", "err");
          if (errorMsg) {
            statusEl.classList.add("err");
            statusEl.textContent = errorMsg;
            if (state.activeModalId !== "modalCreate") toast(errorMsg, "err");
          } else {
            statusEl.classList.add("ok");
            statusEl.textContent = `Info-Hash: ${infoHash}`;
            if (state.activeModalId !== "modalCreate") {
              toast(t(".torrent создан успешно", ".torrent created successfully"), "ok");
            }
            pollState(true);
          }
        }
      };
      const pollCreateStatus = async () => {
        state.createPolling = null;
        try {
          const st = await apiGet("/api/create-torrent/status");
          consecutiveErrors = 0;
          const pct = Math.round((st.fraction || 0) * 100);
          document.getElementById("ctProgressFill").style.width = `${pct}%`;
          document.getElementById("ctProgressPct").textContent = `${pct}%`;
          if (!st.running) {
            if (st.done) {
              finishCreateJob(st.error, st.info_hash);
            } else {
              finishCreateJob(null, null);
            }
            return;
          }
        } catch (_) {
          consecutiveErrors += 1;
          if (consecutiveErrors >= 5) {
            finishCreateJob(t("Потеряна связь при создании .torrent", "Lost connection while creating .torrent"), null);
            return;
          }
        }
        if (state.createRunning) {
          state.createPolling = setTimeout(pollCreateStatus, 250);
        }
      };
      state.createPolling = setTimeout(pollCreateStatus, 250);
    };

    // Player modal
    document.getElementById("btnCopyStreamUrl").onclick = () => copyText(state.currentStreamUrl, t("Ссылка скопирована", "URL copied"));
    document.getElementById("btnOpenExternalStream").onclick = async () => {
      if (!state.currentStreamUrl) return;
      try {
        const res = await apiPost("/api/torrents/action", { action: "open_external_url", url: state.currentStreamUrl });
        if (res && !res.ok && res.error) toast(res.error, "err");
      } catch (_) {
        toast(t("Ошибка сети", "Network error"), "err");
      }
    };

    // Settings modal (instant / debounced auto-save, no Save/Cancel footer needed)
    let settingsAutoSaveTimer = null;
    let settingsSaveInFlight = false;
    let settingsSaveQueued = false;
    let settingsSavedHintTimer = null;

    const flashSettingsSavedHint = () => {
      const el = document.getElementById("settingsSavedHint");
      if (!el) return;
      if (settingsSavedHintTimer) clearTimeout(settingsSavedHintTimer);
      const wasVisible = el.classList.contains("visible");
      el.textContent = t("Сохранено", "Saved");
      el.classList.remove("pulse");
      el.classList.add("visible");
      if (wasVisible) {
        void el.offsetWidth;
        el.classList.add("pulse");
      }
      settingsSavedHintTimer = setTimeout(() => {
        settingsSavedHintTimer = null;
        el.classList.remove("visible", "pulse");
      }, 1300);
    };

    const collectSettingsFromModal = (clampPortInputs = false) => {
      if (!state.settings) return null;
      const activeThemeBtn = document.querySelector("#themeSwatchGrid .theme-card.active");
      const rawStartEl = document.getElementById("setPortStart");
      const rawEndEl = document.getElementById("setPortEnd");
      const pStart = Math.min(65535, Math.max(1024, parseNonNegInt(rawStartEl.value, state.settings.listen_port_start || 51413, 65535)));
      const pEnd = Math.min(65535, Math.max(pStart, parseNonNegInt(rawEndEl.value, pStart, 65535)));
      if (clampPortInputs) {
        rawStartEl.value = pStart;
        rawEndEl.value = pEnd;
      }
      return {
        ...state.settings,
        download_dir: document.getElementById("setDlDir").value.trim() || state.settings.download_dir,
        create_subfolder_default: document.getElementById("setCreateSubfolder").checked,
        auto_public_trackers: document.getElementById("setAutoTrackers").checked,
        start_paused_default: document.getElementById("setStartPaused").checked,
        overwrite_default: document.getElementById("setOverwrite").checked,
        confirm_delete: document.getElementById("setConfirmDelete").checked,
        listen_port_start: pStart,
        listen_port_end: pEnd,
        enable_dht: document.getElementById("setDht").checked,
        enable_upnp: document.getElementById("setUpnp").checked,
        enable_utp: document.getElementById("setUtp").checked,
        enable_lsd: document.getElementById("setLsd").checked,
        ipv4_only: document.getElementById("setIpv4Only").checked,
        download_limit_kib: parseNonNegInt(document.getElementById("setDlLimit").value, 0, 1000000),
        upload_limit_kib: parseNonNegInt(document.getElementById("setUlLimit").value, 0, 1000000),
        alt_download_limit_kib: parseNonNegInt(document.getElementById("setAltDlLimit").value, 0, 1000000),
        alt_upload_limit_kib: parseNonNegInt(document.getElementById("setAltUlLimit").value, 0, 1000000),
        theme: activeThemeBtn ? activeThemeBtn.getAttribute("data-theme-pick") : state.settings.theme,
        marquee_mode: document.getElementById("setMarqueeMode")?.value || state.settings.marquee_mode || "hover",
        language: document.getElementById("setLang").value,
        ui_scale: Math.min(150, Math.max(75, Math.round(Number(document.getElementById("setUiScale").value) || 100))),
        view_mode: document.getElementById("setViewMode").value,
        clipboard_magnet_watch: document.getElementById("setClipboardWatch").checked,
        minimize_to_tray: document.getElementById("setMinimizeToTray").checked,
        start_with_windows: document.getElementById("setAutostart").checked,
      };
    };

    const settingsModalKeys = [
      "download_dir", "create_subfolder_default", "auto_public_trackers",
      "start_paused_default", "overwrite_default", "confirm_delete",
      "listen_port_start", "listen_port_end", "enable_dht", "enable_upnp",
      "enable_utp", "enable_lsd", "ipv4_only", "download_limit_kib",
      "upload_limit_kib", "alt_download_limit_kib", "alt_upload_limit_kib",
      "theme", "marquee_mode", "language", "ui_scale", "view_mode",
      "clipboard_magnet_watch", "minimize_to_tray", "start_with_windows",
    ];

    const hasSettingsDiff = (cur, next) => settingsModalKeys.some((k) => cur[k] !== next[k]);

    const commitSettingsAuto = async (clampPortInputs = false) => {
      if (!state.settings) return;
      if (settingsAutoSaveTimer) {
        clearTimeout(settingsAutoSaveTimer);
        settingsAutoSaveTimer = null;
      }
      if (settingsSaveInFlight) {
        settingsSaveQueued = true;
        return;
      }
      const prev = state.settings;
      const next = collectSettingsFromModal(clampPortInputs);
      if (!next || !hasSettingsDiff(prev, next)) return;

      settingsSaveInFlight = true;
      clearPendingHotkeyScale();
      state.settingsMutationSeq += 1;
      try {
        const res = await apiPost("/api/settings", next);
        if (res && res.ok) {
          state.settings = next;
          state.lastTheme = next.theme;
          state.previewThemePref = null;
          state.lastMarqueeMode = next.marquee_mode;
          document.body.setAttribute("data-marquee", next.marquee_mode);
          applyThemePref(next.theme);
          state.previewLang = null;
          state.lastLang = next.language;
          applyStaticI18n();
          renderAll();
          if (!settingsSaveQueued) {
            flashSettingsSavedHint();
          }
          if (res.restarted) {
            toast(t("Сетевые настройки применены (сессия перезапущена)", "Network settings applied (session restarted)"), "ok");
          }
          pollState(true);
        } else {
          const el = document.getElementById("settingsSavedHint");
          if (el) el.classList.remove("visible", "pulse");
          // Revert autostart checkbox if Windows registry update failed
          const autoEl = document.getElementById("setAutostart");
          if (autoEl) autoEl.checked = !!prev.start_with_windows;
          toast(res?.error || t("Ошибка сохранения настроек", "Failed to save settings"), "err");
        }
      } catch (_) {
        const el = document.getElementById("settingsSavedHint");
        if (el) el.classList.remove("visible", "pulse");
        toast(t("Ошибка сети", "Network error"), "err");
      } finally {
        settingsSaveInFlight = false;
        if (settingsSaveQueued) {
          settingsSaveQueued = false;
          commitSettingsAuto(false);
        }
      }
    };

    const scheduleSettingsAutoSave = (delayMs = 350) => {
      if (settingsAutoSaveTimer) clearTimeout(settingsAutoSaveTimer);
      settingsAutoSaveTimer = setTimeout(() => {
        settingsAutoSaveTimer = null;
        commitSettingsAuto(false);
      }, delayMs);
    };

    // Expose flush helper for closeAllModals() so pending debounced edits save on Esc / X
    window.__flushSettingsAutoSave = () => {
      if (settingsAutoSaveTimer) {
        clearTimeout(settingsAutoSaveTimer);
        settingsAutoSaveTimer = null;
        commitSettingsAuto(true);
      }
    };

    document.querySelectorAll("#settingsNav .snav-item").forEach((btn) => {
      btn.onclick = () => activateSettingsTab(btn.getAttribute("data-stab"));
    });
    document.querySelectorAll("#themeSwatchGrid .theme-card").forEach((btn) => {
      btn.onclick = () => {
        const picked = btn.getAttribute("data-theme-pick");
        state.previewThemePref = picked;
        document.querySelectorAll("#themeSwatchGrid .theme-card").forEach((b) => b.classList.toggle("active", b === btn));
        applyThemePref(picked);
        apiPost("/api/window/preview-theme", { theme: picked }).catch(() => {});
        commitSettingsAuto(false);
      };
    });
    const setUiScaleEl = document.getElementById("setUiScale");
    setUiScaleEl.oninput = () => {
      const scale = syncUiScaleControls(setUiScaleEl.value);
      applyUiScale(scale);
      scheduleSettingsAutoSave(220);
    };
    setUiScaleEl.onchange = () => {
      const scale = syncUiScaleControls(setUiScaleEl.value);
      applyUiScale(scale);
      commitSettingsAuto(false);
    };
    document.querySelectorAll("#uiScalePresets .scale-chip").forEach((btn) => {
      btn.onclick = () => {
        const scale = syncUiScaleControls(btn.getAttribute("data-scale-pick"));
        applyUiScale(scale);
        commitSettingsAuto(false);
      };
    });
    document.getElementById("setLang").onchange = (e) => {
      state.previewLang = e.target.value;
      applyStaticI18n();
      renderAll();
      commitSettingsAuto(false);
    };
    document.getElementById("setViewMode").onchange = () => commitSettingsAuto(false);
    document.getElementById("setMarqueeMode").onchange = () => commitSettingsAuto(false);

    // All boolean switches auto-save immediately on toggle
    for (const id of [
      "setCreateSubfolder", "setAutoTrackers", "setStartPaused",
      "setOverwrite", "setConfirmDelete", "setDht", "setUpnp",
      "setUtp", "setLsd", "setIpv4Only", "setClipboardWatch",
      "setMinimizeToTray", "setAutostart",
    ]) {
      const el = document.getElementById(id);
      if (el) el.onchange = () => commitSettingsAuto(false);
    }

    // Speed limit inputs: live hints + debounced auto-save on input, immediate on change
    for (const id of ["setDlLimit", "setUlLimit", "setAltDlLimit", "setAltUlLimit"]) {
      const el = document.getElementById(id);
      if (el) {
        el.oninput = () => {
          updateSpeedLimitHints();
          scheduleSettingsAutoSave(350);
        };
        el.onchange = () => {
          updateSpeedLimitHints();
          commitSettingsAuto(false);
        };
      }
    }

    // Port inputs: only auto-save on input when valid >= 1024 to avoid restarting session mid-typing
    for (const id of ["setPortStart", "setPortEnd"]) {
      const el = document.getElementById(id);
      if (el) {
        el.oninput = () => {
          const v = Number(el.value);
          if (Number.isInteger(v) && v >= 1024 && v <= 65535) {
            scheduleSettingsAutoSave(650);
          }
        };
        el.onchange = () => commitSettingsAuto(true);
      }
    }

    const setDlDirEl = document.getElementById("setDlDir");
    setDlDirEl.oninput = () => {
      updateSettingsSubfolderHint();
      scheduleSettingsAutoSave(450);
    };
    setDlDirEl.onchange = () => {
      updateSettingsSubfolderHint();
      commitSettingsAuto(false);
    };
    document.getElementById("btnSetDlBrowse").onclick = () => withDialogLock(async () => {
      const res = await apiPost("/api/dialog/pick-folder");
      if (res && res.path) {
        setDlDirEl.value = res.path;
        updateSettingsSubfolderHint();
        commitSettingsAuto(false);
      }
    });
    document.getElementById("btnRandomPort").onclick = () => {
      const start = 49152 + Math.floor(Math.random() * 15000);
      document.getElementById("setPortStart").value = start;
      document.getElementById("setPortEnd").value = Math.min(65535, start + 10);
      commitSettingsAuto(true);
    };
    document.getElementById("btnWinAssoc").onclick = async () => {
      const res = await apiPost("/api/system/associate");
      if (res.ok) toast(t("Ассоциации зарегистрированы", "Associations registered"), "ok");
      else toast(res.error || "Error", "err");
    };
    document.getElementById("btnWinUnassoc").onclick = async () => {
      const res = await apiPost("/api/system/unassociate");
      if (res.ok) toast(t("Ассоциации сняты", "Associations removed"), "ok");
      else toast(res.error || "Error", "err");
    };
    document.getElementById("btnOpenDataDir").onclick = openDataDir;

    // Global click dismiss & clear keyboard menu highlight on mouse move
    const clearKbdOnHover = (e) => {
      if (state.activeMenuKbdIndex !== -1) {
        clearMenuKbdHighlight(e.currentTarget);
        state.activeMenuKbdIndex = -1;
      }
    };
    document.getElementById("contextMenu")?.addEventListener("mousemove", clearKbdOnHover, { passive: true });
    document.querySelectorAll(".mb-menu").forEach((m) => m.addEventListener("mousemove", clearKbdOnHover, { passive: true }));

    document.addEventListener("click", (e) => {
      if (!e.target.closest(".menubar")) closeMenubar();
      if (!e.target.closest(".dropdown-wrap")) document.querySelectorAll(".popover-menu").forEach((p) => p.classList.add("hidden"));
      if (!e.target.closest("#contextMenu")) closeContextMenu();
      if (!e.target.closest(".cs-trigger") && !e.target.closest(".cs-dropdown")) closeCustomSelect();
    });

    // Drag & Drop overlay + instant poll nudge driven by native wry events
    window.__setDndOverlay = (visible) => {
      document.getElementById("dndOverlay")?.classList.toggle("hidden", !visible);
    };
    window.__pollNow = () => pollState(true);
    window.addEventListener("dragover", (e) => {
      if (e.dataTransfer && Array.from(e.dataTransfer.types || []).includes("Files")) {
        e.preventDefault();
      }
    });
    window.addEventListener("drop", (e) => {
      if (e.dataTransfer && Array.from(e.dataTransfer.types || []).includes("Files")) {
        e.preventDefault();
      }
      window.__setDndOverlay(false);
    });
    window.addEventListener("blur", () => window.__setDndOverlay(false));

    // Keyboard shortcuts (layout-independent e.code) + modal Enter confirm + blocking browser hotkeys
    let pasteInFlight = false;
    document.addEventListener("keydown", async (e) => {
      const code = e.code;
      const mod = (e.ctrlKey || e.metaKey) && !e.altKey;
      if (
        e.key === "F5" ||
        (mod && (code === "KeyR" || code === "KeyP" || code === "KeyS" || code === "KeyU")) ||
        (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight"))
      ) {
        e.preventDefault();
        return;
      }

      if (e.key === "Escape") {
        if (activeCustomDropdown) { closeCustomSelect(); return; }
        closeMenubar();
        closeContextMenu();
        closeAllModals();
        closePopovers();
        return;
      }

      // Keyboard navigation inside open menu bar dropdown or right-click context menu
      if (!state.activeModalId && handleMenuKeydown(e)) {
        return;
      }

      // Modal focus trap (Tab / Shift+Tab) + primary Enter shortcuts
      if (state.activeModalId) {
        if (e.key === "Tab") {
          const modalEl = document.getElementById(state.activeModalId);
          const focusables = getFocusableIn(modalEl);
          if (focusables.length > 0) {
            const first = focusables[0];
            const last = focusables[focusables.length - 1];
            const cur = document.activeElement;
            if (e.shiftKey) {
              if (cur === first || !modalEl.contains(cur)) {
                e.preventDefault();
                last.focus();
              }
            } else if (cur === last || !modalEl.contains(cur)) {
              e.preventDefault();
              first.focus();
            }
          }
          return;
        }
        if (e.key === "Enter" && !activeCustomDropdown) {
          const activeTag = (document.activeElement?.tagName || "").toLowerCase();
          if (state.activeModalId === "modalDelete" && activeTag !== "button") {
            e.preventDefault();
            document.getElementById("btnDelConfirm").click();
            return;
          }
          if (state.activeModalId === "modalDeleteCat" && activeTag !== "button") {
            e.preventDefault();
            document.getElementById("btnDelCatConfirm").click();
            return;
          }
          if (state.activeModalId === "modalCategory" && activeTag !== "button") {
            e.preventDefault();
            document.getElementById("btnCatModalSave").click();
            return;
          }
          if (state.activeModalId === "modalAddMagnet" && mod) {
            e.preventDefault();
            document.getElementById("btnAmConfirm").click();
            return;
          }
          if (
            state.activeModalId === "modalAddTorrent" &&
            document.activeElement?.id !== "atFileSearch" &&
            activeTag !== "button"
          ) {
            e.preventDefault();
            const btn = document.getElementById("btnAtConfirm");
            if (!btn.disabled) btn.click();
            return;
          }
        }
        return;
      }

      if (mod && code === "KeyQ") {
        e.preventDefault();
        apiPost("/api/app/quit");
        return;
      }

      if (mod && (code === "KeyF" || code === "KeyK")) {
        e.preventDefault();
        searchInput.focus();
        searchInput.select();
        return;
      }
      if (mod && code === "Comma") {
        e.preventDefault();
        openSettingsModal();
        return;
      }

      if (mod && (code === "Equal" || code === "NumpadAdd" || code === "Minus" || code === "NumpadSubtract" || code === "Digit0" || code === "Numpad0")) {
        e.preventDefault();
        if (!state.settings) return;
        const cur = state.hotkeyScaleTarget ?? Number(state.settings.ui_scale || 100);
        const nextScale = (code === "Digit0" || code === "Numpad0")
          ? 100
          : (code === "Equal" || code === "NumpadAdd")
            ? Math.min(150, cur + 5)
            : Math.max(75, cur - 5);
        if (nextScale !== cur || state.hotkeyScaleTarget !== null) {
          state.hotkeyScaleTarget = nextScale;
          applyUiScale(nextScale);
          toast(`${t("Масштаб интерфейса", "Interface scale")}: ${nextScale}%`, "", { id: "ui-scale", duration: 1600 });
          if (state.hotkeyScaleTimer) clearTimeout(state.hotkeyScaleTimer);
          state.hotkeyScaleTimer = setTimeout(async () => {
            const target = state.hotkeyScaleTarget;
            state.hotkeyScaleTimer = null;
            if (target === null || !state.settings) return;
            const next = { ...state.settings, ui_scale: target };
            state.settingsMutationSeq += 1;
            try {
              const res = await apiPost("/api/settings", next);
              if (res && res.ok) {
                if (state.hotkeyScaleTarget === target) {
                  state.settings = next;
                }
              } else if (state.hotkeyScaleTarget === target) {
                applyUiScale(state.settings.ui_scale ?? 100);
              }
            } catch (_) {
              if (state.hotkeyScaleTarget === target && state.settings) {
                applyUiScale(state.settings.ui_scale ?? 100);
              }
            } finally {
              if (state.hotkeyScaleTarget === target) {
                state.hotkeyScaleTarget = null;
              }
            }
          }, 220);
        }
        return;
      }

      const tag = (document.activeElement?.tagName || "").toLowerCase();
      const inInput = tag === "input" || tag === "textarea" || tag === "select";
      if (inInput) return;

      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        const list = state.lastFilteredList;
        if (!list || list.length === 0) return;
        e.preventDefault();
        const curIdx = state.primarySelectedId !== null
          ? list.findIndex((x) => x.id === state.primarySelectedId)
          : -1;
        let nextIdx;
        if (curIdx < 0) {
          nextIdx = e.key === "ArrowDown" ? 0 : list.length - 1;
        } else {
          nextIdx = e.key === "ArrowDown"
            ? Math.min(list.length - 1, curIdx + 1)
            : Math.max(0, curIdx - 1);
        }
        const nextId = list[nextIdx].id;
        handleRowSelect(nextId, false, e.shiftKey, list, false);
        const activeContainer = state.settings?.view_mode === "cards"
          ? document.getElementById("cardsContainer")
          : document.getElementById("tableBody");
        const rowEl = activeContainer?.querySelector(`[data-tid="${nextId}"]`);
        rowEl?.scrollIntoView({ block: "nearest" });
        return;
      }

      if (mod && code === "KeyO") { e.preventDefault(); pickAndOpenTorrent(); }
      else if (mod && code === "KeyM") { e.preventDefault(); openAddMagnetModal(""); }
      else if (mod && code === "KeyV") {
        e.preventDefault();
        if (pasteInFlight) return;
        pasteInFlight = true;
        try {
          const res = await apiGet("/api/clipboard-paste");
          if (res && res.text) {
            state.dismissedMagnet = res.text;
            hideClipboardBanner();
            openAddMagnetModal(res.text);
          }
        } catch (_) {
        } finally {
          pasteInFlight = false;
        }
      } else if (mod && code === "KeyA") {
        e.preventDefault();
        state.selectedIds.clear();
        state.lastFilteredList.forEach((x) => state.selectedIds.add(x.id));
        if (state.lastFilteredList.length === 0) {
          state.primarySelectedId = null;
          state.selectionAnchorId = null;
        } else {
          if (!state.selectedIds.has(state.primarySelectedId)) {
            state.primarySelectedId = state.lastFilteredList[0].id;
            state.fileEditTorrentId = null;
            state.fileEditDirty = false;
            state.collapsedFolders.clear();
          }
          if (state.selectionAnchorId === null) {
            state.selectionAnchorId = state.primarySelectedId;
          }
        }
        renderAll();
      } else if (e.key === "Delete") {
        const items = state.lastFilteredList.filter((x) => state.selectedIds.has(x.id));
        if (items.length) requestDelete(items);
      } else if (e.key === " ") {
        if (tag === "button" || tag === "a") return;
        const selectedItems = state.lastFilteredList.filter((x) => state.selectedIds.has(x.id));
        if (selectedItems.length > 0) {
          e.preventDefault();
          const primary = getSelectedTorrent() || selectedItems[0];
          const shouldResume = isTorrentStopped(primary.state);
          const ids = selectedItems.map((x) => x.id);
          apiPost("/api/torrents/action", { action: shouldResume ? "resume" : "pause", ids }).then((r) => {
            if (r && !r.ok && r.error) toast(r.error, "warn");
            pollState(true);
          });
        }
      }
    });

    // Resizers (rAF-throttled to avoid compositor/tile white flashes & persist sizes)
    const sbRes = document.getElementById("sidebarResizer");
    sbRes.onmousedown = (e) => {
      e.preventDefault();
      sbRes.classList.add("dragging");
      document.body.classList.add("resizing-col");
      const startX = e.clientX, startW = sbEl.offsetWidth;
      let rafId = 0;
      let pendingW = startW;
      const applySb = () => {
        sbEl.style.width = `${pendingW}px`;
        redrawVisibleCanvases();
      };
      const onMove = (ev) => {
        pendingW = Math.min(320, Math.max(170, startW + (ev.clientX - startX)));
        if (!rafId) {
          rafId = requestAnimationFrame(() => {
            rafId = 0;
            applySb();
          });
        }
      };
      const onUp = () => {
        if (rafId) {
          cancelAnimationFrame(rafId);
          rafId = 0;
        }
        applySb();
        sbRes.classList.remove("dragging");
        document.body.classList.remove("resizing-col");
        window.removeEventListener("mousemove", onMove);
        window.removeEventListener("mouseup", onUp);
        window.removeEventListener("blur", onUp);
        saveUiPrefs();
      };
      window.addEventListener("mousemove", onMove);
      window.addEventListener("mouseup", onUp);
      window.addEventListener("blur", onUp);
    };

    const drRes = document.getElementById("drawerResizer");
    drRes.onmousedown = (e) => {
      e.preventDefault();
      drRes.classList.add("dragging");
      document.body.classList.add("resizing-row");
      const startY = e.clientY, startH = drEl.offsetHeight;
      let rafId = 0;
      let pendingH = startH;
      const applyDr = () => {
        drEl.style.height = `${pendingH}px`;
        if (state.drawerTab === "graph") renderSpeedGraphPane();
      };
      const onMove = (ev) => {
        pendingH = Math.min(window.innerHeight * 0.62, Math.max(145, startH - (ev.clientY - startY)));
        if (!rafId) {
          rafId = requestAnimationFrame(() => {
            rafId = 0;
            applyDr();
          });
        }
      };
      const onUp = () => {
        if (rafId) {
          cancelAnimationFrame(rafId);
          rafId = 0;
        }
        applyDr();
        drRes.classList.remove("dragging");
        document.body.classList.remove("resizing-row");
        window.removeEventListener("mousemove", onMove);
        window.removeEventListener("mouseup", onUp);
        window.removeEventListener("blur", onUp);
        saveUiPrefs();
      };
      window.addEventListener("mousemove", onMove);
      window.addEventListener("mouseup", onUp);
      window.addEventListener("blur", onUp);
    };

    let resizeRafId = 0;
    window.addEventListener("resize", () => {
      closeCustomSelect();
      closeMenubar();
      closeContextMenu();
      closePopovers();
      if (!resizeRafId) {
        resizeRafId = requestAnimationFrame(() => {
          resizeRafId = 0;
          if (drEl.style.height) {
            const maxH = Math.max(145, Math.floor(window.innerHeight * 0.62));
            if (parseInt(drEl.style.height, 10) > maxH) {
              drEl.style.height = `${maxH}px`;
            }
          }
          redrawVisibleCanvases();
        });
      }
    });
    document.querySelectorAll(".modal-body, .settings-content").forEach((el) => {
      el.addEventListener("scroll", closeCustomSelect, { passive: true });
    });
  }

  // Boot
  document.body.setAttribute("data-marquee", "hover");
  applyHiddenColumns();
  hydrateStaticIcons();
  initAllCustomSelects();
  applyStaticI18n();
  wireEvents();
  pollState(true);
  setInterval(pollClipboard, 2500);
})();
