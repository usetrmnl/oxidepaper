import {
    Badge,
    Button,
    Callout,
    Card,
    Checkbox,
    Dropdown,
    Heading,
    Input,
    Link,
    Modal,
    modal,
    Select,
    Switch,
    Text,
    Textarea,
    Tooltip,
} from '@fluxui-dev/react';
import {
    ArrowPathIcon,
    ArrowTopRightOnSquareIcon,
    ArrowUpTrayIcon,
    ChevronDownIcon,
    CodeBracketIcon,
    DocumentDuplicateIcon,
    ExclamationTriangleIcon,
    InformationCircleIcon,
    PencilSquareIcon,
    PhotoIcon,
    PlusIcon,
    TrashIcon,
} from '@heroicons/react/24/outline';
import { Deferred, router, useForm } from '@inertiajs/react';
import { useState, type DragEvent, type ReactNode } from 'react';
import AddToPlaylistModal from '@/components/AddToPlaylistModal';
import HighlightedCode from '@/components/HighlightedCode';
import RecipeDescription from '@/components/RecipeDescription';
import RecipeSource from '@/components/RecipeSource';
import ScreenPreview from '@/components/ScreenPreview';
import TrmnlpInstructions from '@/components/TrmnlpInstructions';
import AppLayout from '@/layouts/AppLayout';
import { timezones } from '@/lib/timezones';
import { timeAgo, type Device, type ModelOption, type PaletteOption } from '@/types/device';
import {
    strategyLabels,
    unsupportedStrategies,
    transformLanguageLabels,
    type CustomField,
    type RecipeFile,
    type Screen,
    type ScreenOption,
} from '@/types/screen';

interface Polling {
    urls: string[];
    error: string | null;
}

interface Props {
    screen: Screen;
    form_fields: CustomField[];
    source_files: RecipeFile[];
    /** Loads after the page, since rendering the URLs takes a moment. */
    polling?: Polling;
    transforms_enabled: boolean;
    default_timezone: string;
    models: ModelOption[];
    palettes: PaletteOption[];
    devices: Device[];
    available_screens: ScreenOption[];
    server_url: string;
}

export default function Show({
    screen,
    form_fields,
    source_files,
    polling,
    transforms_enabled,
    default_timezone,
    models,
    palettes,
    devices,
    available_screens,
    server_url,
}: Props) {
    const [iconError, setIconError] = useState<string | null>(null);

    const destroy = () => {
        if (confirm(`Delete ${screen.name}? It is removed from every device.`)) {
            router.delete(`/screens/${screen.id}`);
        }
    };

    return (
        <div className="space-y-8">
            <div className="flex flex-wrap items-start gap-4">
                <IconDropzone screen={screen} onError={setIconError} />
                <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex items-center gap-2">
                        <Heading size="xl" level={1}>
                            {screen.name}
                        </Heading>
                        <Badge size="sm">{screen.catalog_id ? 'TRMNL catalog' : 'trmnlp'}</Badge>
                    </div>
                    {iconError && <Text className="text-sm text-red-600 dark:text-red-400">{iconError}</Text>}
                    {screen.description && <RecipeDescription html={screen.description} className="max-w-3xl" />}
                    <div className="flex flex-wrap gap-4">
                        {screen.learn_more_url && <ExternalLink href={screen.learn_more_url}>Learn more</ExternalLink>}
                        {screen.recipe_url && <ExternalLink href={screen.recipe_url}>View on TRMNL</ExternalLink>}
                        <Text size="sm" variant="subtle" className="font-mono">
                            trmnlp id {screen.trmnlp_id}
                        </Text>
                    </div>
                </div>
                <div className="flex gap-2">
                    {devices.length > 0 ? (
                        <Modal.Trigger name="add-to-playlist">
                            <Button variant="primary" icon={PlusIcon}>
                                Add to Playlist
                            </Button>
                        </Modal.Trigger>
                    ) : (
                        <Tooltip content="Connect a device first">
                            <div>
                                <Button variant="primary" icon={PlusIcon} disabled>
                                    Add to Playlist
                                </Button>
                            </div>
                        </Tooltip>
                    )}
                    <Dropdown align="end">
                        <Dropdown.Trigger>
                            <Button variant="ghost" icon={CodeBracketIcon} iconTrailing={ChevronDownIcon}>
                                Edit
                            </Button>
                        </Dropdown.Trigger>
                        <Dropdown.Menu>
                            <Dropdown.Item icon={PencilSquareIcon} onClick={() => modal('edit-recipe').open()}>
                                Edit with trmnlp
                            </Dropdown.Item>
                            <Dropdown.Item icon={CodeBracketIcon} onClick={() => modal('view-source').open()}>
                                View Source
                            </Dropdown.Item>
                        </Dropdown.Menu>
                    </Dropdown>
                    <Modal.Trigger name="duplicate-screen">
                        <Button variant="ghost" icon={DocumentDuplicateIcon} tooltip="Duplicate" />
                    </Modal.Trigger>
                    <Button variant="ghost" icon={TrashIcon} tooltip="Delete" onClick={destroy} />
                </div>
            </div>
            <EditRecipeModal screen={screen} serverUrl={server_url} />
            <ViewSourceModal files={source_files} />
            <DuplicateModal screen={screen} />
            <AddToPlaylistModal
                devices={devices}
                screens={available_screens}
                title="Add to playlist"
                description="Show this screen on a device, on its own or in a mashup with others."
                initialLayout="1x1"
                initialSlots={[{ screen_id: screen.id, cell: null }]}
            />

            <div className="grid gap-8 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
                <div className="space-y-8">
                    <SettingsForm screen={screen} fields={form_fields} defaultTimezone={default_timezone} />
                    <DataSection screen={screen} polling={polling} transformsEnabled={transforms_enabled} />
                </div>
                <section className="space-y-3">
                    <Heading size="lg" level={2}>
                        Preview
                    </Heading>
                    <ScreenPreview
                        screenId={screen.id}
                        version={`${screen.updated_at}-${screen.data_payload_updated_at}`}
                        models={models}
                        palettes={palettes}
                    />
                </section>
            </div>
        </div>
    );
}

Show.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

const iconTypes = ['image/png', 'image/jpeg', 'image/webp', 'image/svg+xml'];

/** The screen's icon, which takes a dropped or chosen image to set or replace it. */
function IconDropzone({ screen, onError }: { screen: Screen; onError: (error: string | null) => void }) {
    const [dragging, setDragging] = useState(false);
    const [uploading, setUploading] = useState(false);

    const upload = (file: File | undefined) => {
        if (!file) {
            return;
        }
        if (!iconTypes.includes(file.type)) {
            onError('The icon must be a PNG, JPEG, WebP or SVG image.');
            return;
        }

        onError(null);
        router.post(
            `/screens/${screen.id}/icon`,
            { icon: file },
            {
                preserveScroll: true,
                forceFormData: true,
                onStart: () => setUploading(true),
                onFinish: () => setUploading(false),
                onError: (errors) => onError(errors.icon ?? null),
            },
        );
    };

    const dragOver = (event: DragEvent) => {
        event.preventDefault();
        setDragging(true);
    };

    const drop = (event: DragEvent) => {
        event.preventDefault();
        setDragging(false);
        upload(event.dataTransfer.files[0]);
    };

    return (
        <Tooltip content={screen.icon_url ? 'Replace icon' : 'Drop a PNG, JPEG, WebP or SVG icon'}>
            <label
                className={`group relative flex size-10 shrink-0 cursor-pointer items-center justify-center rounded-md ${
                    uploading ? 'opacity-50' : ''
                } ${
                    screen.icon_url
                        ? ''
                        : `border-2 border-dashed ${
                              dragging
                                  ? 'border-zinc-500 bg-zinc-100 dark:border-zinc-300 dark:bg-zinc-800'
                                  : 'border-zinc-300 hover:border-zinc-400 dark:border-zinc-600 dark:hover:border-zinc-500'
                          }`
                }`}
                onDragOver={dragOver}
                onDragLeave={() => setDragging(false)}
                onDrop={drop}
            >
                <input
                    type="file"
                    accept={iconTypes.join(',')}
                    className="sr-only"
                    disabled={uploading}
                    onChange={(event) => {
                        upload(event.target.files?.[0]);
                        event.target.value = '';
                    }}
                />
                {screen.icon_url ? (
                    <>
                        <img src={screen.icon_url} alt="" className="size-10" />
                        <span
                            className={`absolute inset-0 flex items-center justify-center rounded-md bg-zinc-900/60 text-white transition-opacity ${
                                dragging ? 'opacity-100' : 'opacity-0 group-hover:opacity-100'
                            }`}
                        >
                            <ArrowUpTrayIcon className="size-5" />
                        </span>
                    </>
                ) : (
                    <PhotoIcon className="size-5 text-zinc-400" />
                )}
            </label>
        </Tooltip>
    );
}

function ExternalLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link href={href} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 text-sm">
            {children}
            <ArrowTopRightOnSquareIcon className="size-3.5" />
        </Link>
    );
}

function EditRecipeModal({ screen, serverUrl }: { screen: Screen; serverUrl: string }) {
    return (
        <Modal name="edit-recipe" className="w-full max-w-2xl">
            <div className="space-y-6">
                <div>
                    <Heading size="lg">Edit with trmnlp</Heading>
                    <Text className="mt-1">
                        Edit the templates and settings on your computer and push them back here.
                    </Text>
                </div>
                <TrmnlpInstructions serverUrl={serverUrl} recipe={{ trmnlpId: screen.trmnlp_id, name: screen.name }} />
            </div>
        </Modal>
    );
}

function ViewSourceModal({ files }: { files: RecipeFile[] }) {
    return (
        <Modal name="view-source" className="flex h-[90vh] w-[95vw] max-w-none flex-col gap-4">
            <Heading size="lg" className="pr-10">
                Source
            </Heading>
            <Callout
                icon={InformationCircleIcon}
                color="zinc"
                inline
                text="The source is read-only here. Edit it with trmnlp and push it back."
                actions={
                    <Button
                        size="sm"
                        icon={PencilSquareIcon}
                        onClick={() => {
                            modal('view-source').close();
                            modal('edit-recipe').open();
                        }}
                    >
                        Edit with trmnlp
                    </Button>
                }
            />
            <RecipeSource files={files} />
        </Modal>
    );
}

function DuplicateModal({ screen }: { screen: Screen }) {
    const form = useForm({ name: `${screen.name} (copy)` });

    return (
        <Modal name="duplicate-screen" className="w-full max-w-md">
            <form
                className="space-y-6"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post(`/screens/${screen.id}/duplicates`);
                }}
            >
                <div>
                    <Heading size="lg">Duplicate screen</Heading>
                    <Text className="mt-1">The copy starts with the same configuration and isn’t on any device.</Text>
                </div>
                <Input
                    label="Name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    error={form.errors.name}
                    autoFocus
                />
                <div className="flex justify-end">
                    <Button type="submit" variant="primary" loading={form.processing}>
                        Duplicate
                    </Button>
                </div>
            </form>
        </Modal>
    );
}

interface SettingsFormProps {
    screen: Screen;
    fields: CustomField[];
    defaultTimezone: string;
}

type ConfigValue = Screen['configuration'][string];

function SettingsForm({ screen, fields, defaultTimezone }: SettingsFormProps) {
    const form = useForm({
        name: screen.name,
        data_stale_minutes: screen.data_stale_minutes,
        configuration: withTimezoneDefaults(screen.configuration, fields, defaultTimezone),
    });

    const setValue = (keyname: string, value: ConfigValue) =>
        form.setData('configuration', { ...form.data.configuration, [keyname]: value });

    return (
        <form
            className="space-y-4"
            onSubmit={(event) => {
                event.preventDefault();
                form.put(`/screens/${screen.id}`, { preserveScroll: true });
            }}
        >
            <Heading size="lg" level={2}>
                Configuration
            </Heading>
            <Input
                label="Name"
                value={form.data.name}
                onChange={(event) => form.setData('name', event.target.value)}
                error={form.errors.name}
            />
            <Input
                type="number"
                label="Refresh interval"
                description="Minutes between fetches of the recipe’s data."
                min={1}
                max={10080}
                value={form.data.data_stale_minutes}
                onChange={(event) => form.setData('data_stale_minutes', Number(event.target.value))}
                error={form.errors.data_stale_minutes}
            />
            {fields.map((field) => (
                <CustomFieldInput
                    key={field.keyname}
                    field={field}
                    value={form.data.configuration[field.keyname]}
                    onChange={(value) => setValue(field.keyname, value)}
                />
            ))}
            <Button type="submit" variant="primary" loading={form.processing}>
                Save
            </Button>
        </form>
    );
}

interface CustomFieldInputProps {
    field: CustomField;
    value: ConfigValue | undefined;
    onChange: (value: ConfigValue) => void;
}

/** One of the recipe's custom fields, drawn according to its TRMNL field type. */
function CustomFieldInput({ field, value, onChange }: CustomFieldInputProps) {
    const label = field.name ?? field.keyname;
    const description = field.description ?? field.help_text;
    const text = value === undefined || value === null ? '' : String(value);

    switch (field.field_type) {
        case 'text':
        case 'code':
            return (
                <Textarea
                    label={label}
                    description={description}
                    placeholder={field.placeholder}
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            );
        case 'select':
            if (field.multiple === true) {
                return (
                    <Checkbox.Group
                        label={label}
                        description={description}
                        value={selectedValues(value)}
                        onValueChange={onChange}
                    >
                        {options(field).map((option) => (
                            <Checkbox key={option.value} value={option.value} label={option.label} />
                        ))}
                    </Checkbox.Group>
                );
            }

            return (
                <Select label={label} description={description} value={text} onValueChange={onChange}>
                    {options(field).map((option) => (
                        <Select.Option key={option.value} value={option.value}>
                            {option.label}
                        </Select.Option>
                    ))}
                </Select>
            );
        case 'boolean':
            return (
                <div className="flex items-start justify-between gap-6">
                    <div>
                        <Text className="font-medium">{label}</Text>
                        {description && <Text variant="subtle">{description}</Text>}
                    </div>
                    <Switch
                        aria-label={label}
                        checked={value === true || value === 'true'}
                        onCheckedChange={onChange}
                    />
                </div>
            );
        case 'time_zone':
            return (
                <Select label={label} description={description} value={text} onValueChange={onChange}>
                    {timezones(text).map((timezone) => (
                        <Select.Option key={timezone} value={timezone}>
                            {timezone.replaceAll('_', ' ')}
                        </Select.Option>
                    ))}
                </Select>
            );
        case 'copyable':
        case 'copyable_webhook_url':
            return null;
        default:
            return (
                <Input
                    type={inputType(field.field_type)}
                    label={label}
                    description={description}
                    placeholder={field.placeholder}
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            );
    }
}

/** Timezone fields without a value start in the server's default timezone. */
function withTimezoneDefaults(
    configuration: Screen['configuration'],
    fields: CustomField[],
    defaultTimezone: string,
): Screen['configuration'] {
    const defaults = fields
        .filter((field) => field.field_type === 'time_zone' && !configuration[field.keyname])
        .map((field) => [field.keyname, defaultTimezone]);

    return { ...configuration, ...Object.fromEntries(defaults) };
}

/**
 * TRMNL lists select options as plain values or as `{ label: value }` pairs. A plain value is stored lowercased with
 * spaces as underscores, so "0 - Sunday" becomes "0_-_sunday", matching the defaults recipes declare.
 */
function options(field: CustomField): { label: string; value: string }[] {
    return (field.options ?? []).flatMap((option) =>
        typeof option === 'object' && option !== null
            ? Object.entries(option).map(([label, value]) => ({ label, value: String(value) }))
            : [{ label: String(option), value: String(option).replaceAll(' ', '_').toLowerCase() }],
    );
}

/** The ticked options of a multiple select, which recipes may also default to as comma-separated text. */
function selectedValues(value: ConfigValue | undefined): string[] {
    if (Array.isArray(value)) {
        return value.map(String);
    }

    return String(value ?? '')
        .split(',')
        .map((item) => item.trim())
        .filter((item) => item !== '');
}

function inputType(fieldType: string): string {
    return { number: 'number', password: 'password', date: 'date', time: 'time', url: 'url' }[fieldType] ?? 'text';
}

interface DataSectionProps {
    screen: Screen;
    polling?: Polling;
    transformsEnabled: boolean;
}

function DataSection({ screen, polling, transformsEnabled }: DataSectionProps) {
    const hasTransform = screen.transform_language != null && screen.transform_code != null;
    const fetches = screen.data_strategy === 'polling' || (screen.data_strategy === 'static' && hasTransform);
    const unsupported = unsupportedStrategies[screen.data_strategy];

    return (
        <section className="space-y-3">
            <div className="flex items-center gap-2">
                <Heading size="lg" level={2} className="flex-1">
                    Data
                </Heading>
                <Badge size="sm">{strategyLabels[screen.data_strategy]}</Badge>
            </div>

            {screen.data_strategy === 'polling' && (
                <>
                    <Card size="sm" className="space-y-2">
                        <Text size="sm" variant="subtle">
                            {screen.polling_verb.toUpperCase()} with the current configuration:
                        </Text>
                        <Deferred data="polling" fallback={<Text variant="subtle">Loading…</Text>}>
                            {polling?.urls.map((url) => (
                                <code key={url} className="block font-mono text-sm break-all">
                                    {url}
                                </code>
                            ))}
                            {polling?.urls.length === 0 && !polling.error && (
                                <Text variant="subtle">The recipe has no polling URL.</Text>
                            )}
                        </Deferred>
                    </Card>
                    {polling?.error && (
                        <Callout icon={ExclamationTriangleIcon} color="red" className="wrap-anywhere">
                            {polling.error}
                        </Callout>
                    )}
                    {screen.error && (
                        <Callout icon={ExclamationTriangleIcon} color="amber" className="wrap-anywhere">
                            The last fetch failed: {screen.error}
                        </Callout>
                    )}
                </>
            )}
            {screen.data_strategy === 'static' && (
                <Text variant="subtle">
                    {hasTransform
                        ? 'The recipe generates its data with its transform.'
                        : 'The recipe brings its own static data.'}
                </Text>
            )}
            {unsupported && <Text variant="subtle">{unsupported}</Text>}

            {hasTransform && !unsupported && <TransformCard screen={screen} transformsEnabled={transformsEnabled} />}

            {fetches && (
                <div className="flex items-center gap-3">
                    <Button
                        size="sm"
                        icon={ArrowPathIcon}
                        onClick={() => router.post(`/screens/${screen.id}/fetch`, {}, { preserveScroll: true })}
                    >
                        Refresh data
                    </Button>
                    <Text size="sm" variant="subtle">
                        {screen.data_payload_updated_at
                            ? `Fetched ${timeAgo(screen.data_payload_updated_at)}`
                            : 'Not fetched yet'}
                    </Text>
                </div>
            )}

            {screen.data_payload != null && (
                <details>
                    <summary className="cursor-pointer text-sm text-zinc-500">Current data</summary>
                    <div className="mt-2">
                        <HighlightedCode code={JSON.stringify(screen.data_payload, null, 2)} language="json" />
                    </div>
                </details>
            )}
        </section>
    );
}

function TransformCard({ screen, transformsEnabled }: { screen: Screen; transformsEnabled: boolean }) {
    return (
        <div className="space-y-2">
            {screen.transform_language && screen.transform_code && (
                <details>
                    <summary className="cursor-pointer text-sm text-zinc-500">
                        Transform source ({transformLanguageLabels[screen.transform_language]})
                    </summary>
                    <div className="mt-2">
                        <HighlightedCode code={screen.transform_code} language={screen.transform_language} />
                    </div>
                </details>
            )}
            {!transformsEnabled && (
                <Callout icon={ExclamationTriangleIcon} color="amber" className="wrap-anywhere">
                    Transforms are disabled. Set TRANSFORM_RUNNER_URL to a transform runner to run this transform.
                </Callout>
            )}
            {screen.transform_error && (
                <Callout icon={ExclamationTriangleIcon} color="red" className="wrap-anywhere">
                    <span className="block">The last transform failed; the recipe shows its untransformed data.</span>
                    <pre className="mt-2 font-mono text-xs whitespace-pre-wrap">{screen.transform_error}</pre>
                </Callout>
            )}
        </div>
    );
}
