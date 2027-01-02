export type RecipeStrategy = 'polling' | 'static' | 'webhook' | 'plugin_merge' | 'async_polling';

export type TransformLanguage = 'node' | 'python' | 'ruby' | 'php';

export const transformLanguageLabels: Record<TransformLanguage, string> = {
    node: 'JavaScript',
    python: 'Python',
    ruby: 'Ruby',
    php: 'PHP',
};

/** A TRMNL recipe, installed from the TRMNL catalog or pushed with trmnlp. */
export interface Screen {
    id: number;
    name: string;
    trmnlp_id: string;
    catalog_id: number | null;
    recipe_url: string | null;
    description: string | null;
    learn_more_url: string | null;
    icon_url: string | null;
    screenshot_url: string | null;
    data_strategy: RecipeStrategy;
    polling_url: string | null;
    polling_verb: 'get' | 'post';
    configuration: Record<string, string | number | boolean | string[] | null>;
    data_payload: unknown;
    data_stale_minutes: number;
    data_payload_updated_at: string | null;
    error: string | null;
    transform_language: TransformLanguage | null;
    transform_code: string | null;
    transform_error: string | null;
    /** How many playlist items show this screen, alone or in a mashup. */
    slots_count?: number;
    updated_at: string;
}

/** A custom field of a recipe's settings.yml, as TRMNL defines it. */
export interface CustomField {
    keyname: string;
    field_type: string;
    name?: string;
    description?: string;
    help_text?: string;
    placeholder?: string;
    default?: unknown;
    optional?: boolean;
    /** Whether a select takes several options, stored as an array. */
    multiple?: boolean;
    options?: (string | number | boolean | Record<string, string | number | boolean>)[];
}

/** The TRMNL Framework mashup layouts, named after their `mashup--*` classes; `1x1` shows one screen. */
export type MashupLayout = '1x1' | '1Lx1R' | '1Lx2R' | '2Lx1R' | '1Tx1B' | '2Tx1B' | '1Tx2B' | '2x2' | '3x3';

/** Where a screen sits on the 3x3 grid layout: its first column and row (1–3) and how many it spans. */
export type GridCell = {
    col: number;
    row: number;
    col_span: number;
    row_span: number;
};

/** A screen in one slot of a playlist item. */
export interface PlaylistSlot {
    id: number;
    name: string;
    cell: GridCell | null;
}

/** An entry on a device's playlist, one screen or a mashup, with its cached image for that device's model. */
export interface PlaylistItem {
    id: number;
    layout: MashupLayout;
    name: string;
    screens: PlaylistSlot[];
    image_url: string | null;
    /** Seconds the item stays up; `null` moves on at every refresh. */
    duration: number | null;
    schedule: ScheduleRule[];
}

/**
 * The fixed layouts on a 2x2 grid, each slot as a CSS `grid-area` (row start / column start / row end / column end),
 * in the order the server fills them.
 */
export const fixedLayouts: { layout: Exclude<MashupLayout, '3x3'>; label: string; areas: string[] }[] = [
    { layout: '1x1', label: 'Full screen', areas: ['1 / 1 / 3 / 3'] },
    { layout: '1Lx1R', label: 'Left and right', areas: ['1 / 1 / 3 / 2', '1 / 2 / 3 / 3'] },
    { layout: '1Lx2R', label: 'One left, two right', areas: ['1 / 1 / 3 / 2', '1 / 2 / 2 / 3', '2 / 2 / 3 / 3'] },
    { layout: '2Lx1R', label: 'Two left, one right', areas: ['1 / 1 / 2 / 2', '2 / 1 / 3 / 2', '1 / 2 / 3 / 3'] },
    { layout: '1Tx1B', label: 'Top and bottom', areas: ['1 / 1 / 2 / 3', '2 / 1 / 3 / 3'] },
    { layout: '2Tx1B', label: 'Two top, one bottom', areas: ['1 / 1 / 2 / 2', '1 / 2 / 2 / 3', '2 / 1 / 3 / 3'] },
    { layout: '1Tx2B', label: 'One top, two bottom', areas: ['1 / 1 / 2 / 3', '2 / 1 / 3 / 2', '2 / 2 / 3 / 3'] },
    {
        layout: '2x2',
        label: 'Quadrants',
        areas: ['1 / 1 / 2 / 2', '1 / 2 / 2 / 3', '2 / 1 / 3 / 2', '2 / 2 / 3 / 3'],
    },
];

export function cellArea(cell: GridCell): string {
    return `${cell.row} / ${cell.col} / ${cell.row + cell.row_span} / ${cell.col + cell.col_span}`;
}

export function cellsOverlap(a: GridCell, b: GridCell): boolean {
    return (
        a.col < b.col + b.col_span &&
        b.col < a.col + a.col_span &&
        a.row < b.row + b.row_span &&
        b.row < a.row + a.row_span
    );
}

/** Days of the week (0 is Sunday) and a time window, in the device's timezone, when a screen may show. */
export type ScheduleRule = {
    days: number[];
    from: string;
    to: string;
};

export const durationOptions: { seconds: number; label: string }[] = [
    { seconds: 300, label: '5 min' },
    { seconds: 600, label: '10 min' },
    { seconds: 900, label: '15 min' },
    { seconds: 1800, label: '30 min' },
    { seconds: 3600, label: '1 hour' },
    { seconds: 7200, label: '2 hours' },
    { seconds: 14_400, label: '4 hours' },
    { seconds: 28_800, label: '8 hours' },
    { seconds: 43_200, label: '12 hours' },
    { seconds: 86_400, label: '24 hours' },
];

export const weekdayInitials = ['S', 'M', 'T', 'W', 'T', 'F', 'S'];

const weekdayNames = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

export function durationLabel(seconds: number | null): string {
    if (seconds === null) {
        return 'Device Default';
    }

    return durationOptions.find((option) => option.seconds === seconds)?.label ?? `${Math.round(seconds / 60)} min`;
}

/** A short description of a schedule rule, such as `Mon–Fri 09:30–20:00`. */
export function scheduleRuleLabel(rule: ScheduleRule): string {
    const days = [...rule.days].sort((a, b) => a - b);
    const consecutive = days.length > 2 && days.every((day, index) => index === 0 || day === days[index - 1] + 1);
    const dayLabel =
        days.length === 7
            ? 'Daily'
            : consecutive
              ? `${weekdayNames[days[0]]}–${weekdayNames[days[days.length - 1]]}`
              : days.map((day) => weekdayNames[day]).join(', ');

    return `${dayLabel} ${rule.from}–${rule.to}`;
}

export type ScreenOption = Pick<Screen, 'id' | 'name'>;

/** A recipe as the TRMNL catalog lists it. */
export interface CatalogRecipe {
    id: number;
    name: string;
    description: string | null;
    icon_url: string | null;
    screenshot_url: string | null;
    recipe_url: string | null;
    installs: number;
    forks: number;
    categories: string[];
}

export const strategyLabels: Record<RecipeStrategy, string> = {
    polling: 'Polling',
    static: 'Static',
    webhook: 'Webhook',
    plugin_merge: 'Plugin merge',
    async_polling: 'Async polling',
};

/** Why OxidePaper can't feed a recipe of the strategy its data, for the strategies it can't. */
export const unsupportedStrategies: Partial<Record<RecipeStrategy, string>> = {
    webhook: 'This recipe expects data pushed by webhook, which OxidePaper doesn’t receive yet.',
    plugin_merge: 'This recipe merges data fetched by other TRMNL plugins, which OxidePaper doesn’t support.',
    async_polling: 'This recipe uses async polling, which OxidePaper doesn’t support yet.',
};

export interface RecipeFile {
    name: string;
    language: 'yaml' | 'liquid' | TransformLanguage;
    code: string;
}

/** A catalog recipe's source and what keeps it from working in OxidePaper, shown before installing it. */
export interface RecipePreview {
    name: string;
    strategy: RecipeStrategy;
    issues: string[];
    files: RecipeFile[];
}
