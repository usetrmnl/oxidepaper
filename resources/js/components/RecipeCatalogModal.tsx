import { Badge, Button, Callout, Heading, Input, Modal, Select, Switch, Text } from '@fluxui-dev/react';
import {
    ArrowDownTrayIcon,
    ArrowLeftIcon,
    ExclamationTriangleIcon,
    MagnifyingGlassIcon,
} from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import RecipeDescription from '@/components/RecipeDescription';
import RecipeSource from '@/components/RecipeSource';
import { getJson } from '@/lib/http';
import { type CatalogRecipe, type RecipePreview, strategyLabels } from '@/types/screen';

type CatalogSort = 'popularity' | 'newest' | 'oldest';

const sortOptions: { value: CatalogSort; label: string }[] = [
    { value: 'popularity', label: 'Popularity' },
    { value: 'newest', label: 'Newest' },
    { value: 'oldest', label: 'Oldest' },
];

const reviewKey = 'recipe-catalog.review-source';

/**
 * Installs a catalog recipe as a new screen, added to the device's playlist when there is one.
 * The catalog stays open so several recipes can be installed in a row.
 */
function installRecipe(
    recipeId: number,
    deviceId: number | null,
    callbacks: { onSuccess?: () => void; onFinish: () => void },
) {
    router.post(
        deviceId ? `/screens/imports?device=${deviceId}` : '/screens/imports',
        { catalog_id: recipeId },
        {
            preserveState: true,
            preserveScroll: true,
            ...callbacks,
        },
    );
}

/** Whether to read a recipe's source before installing it, remembered between visits. */
function useReviewSource(): [boolean, (review: boolean) => void] {
    const [review, setReview] = useState(
        () => typeof window === 'undefined' || window.localStorage.getItem(reviewKey) !== 'false',
    );

    const update = (value: boolean) => {
        window.localStorage.setItem(reviewKey, String(value));
        setReview(value);
    };

    return [review, update];
}

interface CatalogPage {
    recipes: CatalogRecipe[];
    next_page: number | null;
}

/** Browses the TRMNL recipe catalog and installs a recipe as a new screen. */
export default function RecipeCatalogModal({ deviceId }: { deviceId: number | null }) {
    return (
        <Modal name="recipe-catalog" className="flex h-[90vh] w-[95vw] max-w-none flex-col">
            <Catalog deviceId={deviceId} />
        </Modal>
    );
}

function Catalog({ deviceId }: { deviceId: number | null }) {
    const [search, setSearch] = useState('');
    const [sort, setSort] = useState<CatalogSort>('popularity');
    const [recipes, setRecipes] = useState<CatalogRecipe[]>([]);
    const [nextPage, setNextPage] = useState<number | null>(null);
    const [page, setPage] = useState(1);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);
    const [selected, setSelected] = useState<CatalogRecipe | null>(null);
    const [reviewSource, setReviewSource] = useReviewSource();
    const [installingId, setInstallingId] = useState<number | null>(null);

    const open = (recipe: CatalogRecipe) => {
        if (reviewSource) {
            setSelected(recipe);
            return;
        }

        setInstallingId(recipe.id);
        installRecipe(recipe.id, deviceId, {
            onFinish: () => setInstallingId(null),
        });
    };

    useEffect(() => {
        setPage(1);
    }, [search, sort]);

    useEffect(() => {
        const controller = new AbortController();
        const timer = setTimeout(
            () => {
                setLoading(true);
                const query = new URLSearchParams({
                    page: String(page),
                    sort,
                    ...(search ? { search } : {}),
                });
                getJson<CatalogPage>(`/recipe-catalog?${query}`, controller.signal)
                    .then((result) => {
                        setRecipes((current) => (page === 1 ? result.recipes : [...current, ...result.recipes]));
                        setNextPage(result.next_page);
                        setError(null);
                    })
                    .catch((reason: Error) => {
                        if (reason.name !== 'AbortError') {
                            setError(reason.message);
                        }
                    })
                    .finally(() => {
                        if (!controller.signal.aborted) {
                            setLoading(false);
                        }
                    });
            },
            page === 1 ? 300 : 0,
        );

        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [search, sort, page]);

    return (
        <>
            {selected && (
                <Preview
                    recipe={selected}
                    deviceId={deviceId}
                    onBack={() => setSelected(null)}
                    onInstalled={() => setSelected(null)}
                />
            )}
            <div className={`min-h-0 flex-1 flex-col gap-4 ${selected ? 'hidden' : 'flex'}`}>
                <div className="flex flex-wrap items-center gap-4 pr-10">
                    <div>
                        <Heading size="lg">TRMNL recipe catalog</Heading>
                        <Text variant="subtle">Recipes shared by the TRMNL community.</Text>
                    </div>
                    <div className="flex-1" />
                    <Switch
                        label="Review before installing"
                        align="start"
                        checked={reviewSource}
                        onCheckedChange={setReviewSource}
                    />
                    <Select
                        aria-label="Sort recipes"
                        value={sort}
                        onValueChange={(value) => setSort(value as CatalogSort)}
                        className="w-40"
                    >
                        {sortOptions.map((option) => (
                            <Select.Option key={option.value} value={option.value}>
                                {option.label}
                            </Select.Option>
                        ))}
                    </Select>
                    <Input
                        icon={MagnifyingGlassIcon}
                        placeholder="Search recipes…"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        aria-label="Search recipes"
                        className="w-full sm:w-80"
                        autoFocus
                    />
                </div>

                {error && (
                    <Callout icon={ExclamationTriangleIcon} color="red">
                        {error}
                    </Callout>
                )}

                <div className="min-h-0 flex-1 overflow-y-auto">
                    {!loading && recipes.length === 0 && !error ? (
                        <Text variant="subtle" className="py-12 text-center">
                            No recipes match “{search}”.
                        </Text>
                    ) : (
                        <ul className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
                            {recipes.map((recipe) => (
                                <RecipeCard
                                    key={recipe.id}
                                    recipe={recipe}
                                    installing={installingId === recipe.id}
                                    disabled={installingId !== null}
                                    onInstall={() => open(recipe)}
                                />
                            ))}
                        </ul>
                    )}

                    <div className="flex justify-center py-6">
                        {loading ? (
                            <Text variant="subtle">Loading recipes…</Text>
                        ) : (
                            nextPage && (
                                <Button variant="ghost" onClick={() => setPage(nextPage)}>
                                    Load more
                                </Button>
                            )
                        )}
                    </div>
                </div>
            </div>
        </>
    );
}

interface PreviewProps {
    recipe: CatalogRecipe;
    deviceId: number | null;
    onBack: () => void;
    onInstalled: () => void;
}

/** A recipe's files and compatibility issues, read from its archive before it is installed. */
function Preview({ recipe, deviceId, onBack, onInstalled }: PreviewProps) {
    const [preview, setPreview] = useState<RecipePreview | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [installing, setInstalling] = useState(false);

    useEffect(() => {
        const controller = new AbortController();
        getJson<RecipePreview>(`/recipe-catalog/${recipe.id}`, controller.signal)
            .then(setPreview)
            .catch((reason: Error) => {
                if (reason.name !== 'AbortError') {
                    setError(reason.message);
                }
            });

        return () => controller.abort();
    }, [recipe.id]);

    const install = () => {
        setInstalling(true);
        installRecipe(recipe.id, deviceId, {
            onSuccess: onInstalled,
            onFinish: () => setInstalling(false),
        });
    };

    const compatible = preview !== null && preview.issues.length === 0;

    return (
        <div className="flex min-h-0 flex-1 flex-col gap-4">
            <div className="flex flex-wrap items-center gap-3 pr-10">
                <Button variant="ghost" size="sm" icon={ArrowLeftIcon} onClick={onBack}>
                    Back
                </Button>
                {recipe.icon_url && <img src={recipe.icon_url} alt="" className="size-6 shrink-0" />}
                <Heading size="lg" className="truncate">
                    {recipe.name}
                </Heading>
                {preview && <Badge size="sm">{strategyLabels[preview.strategy]}</Badge>}
                <div className="flex-1" />
                <Button
                    variant={compatible ? 'primary' : 'filled'}
                    icon={ArrowDownTrayIcon}
                    loading={installing}
                    disabled={preview === null}
                    onClick={install}
                >
                    {preview && !compatible ? 'Trust & Install anyway' : 'Trust & Install'}
                </Button>
            </div>

            {error && (
                <Callout icon={ExclamationTriangleIcon} color="red">
                    {error}
                </Callout>
            )}

            {preview && preview.issues.length > 0 && (
                <Callout icon={ExclamationTriangleIcon} color="amber" heading="This recipe may not work in OxidePaper">
                    <ul className="list-disc space-y-1 pl-4">
                        {preview.issues.map((issue) => (
                            <li key={issue}>{issue}</li>
                        ))}
                    </ul>
                </Callout>
            )}

            {!preview && !error && <Text variant="subtle">Reading the recipe…</Text>}

            {preview && <RecipeSource files={preview.files} />}
        </div>
    );
}

interface RecipeCardProps {
    recipe: CatalogRecipe;
    installing: boolean;
    disabled: boolean;
    onInstall: () => void;
}

function RecipeCard({ recipe, installing, disabled, onInstall }: RecipeCardProps) {
    return (
        <li className="flex flex-col overflow-hidden rounded-lg border border-zinc-200 bg-white dark:border-zinc-700 dark:bg-zinc-800">
            <div className="aspect-5/3 border-b border-zinc-200 bg-zinc-100 dark:border-zinc-700 dark:bg-zinc-900">
                {recipe.screenshot_url && (
                    <img src={recipe.screenshot_url} alt="" loading="lazy" className="size-full object-contain" />
                )}
            </div>
            <div className="flex flex-1 flex-col gap-2 p-3">
                <div className="flex items-center gap-2">
                    {recipe.icon_url && <img src={recipe.icon_url} alt="" className="size-5 shrink-0" />}
                    <Text variant="strong" className="truncate">
                        {recipe.name}
                    </Text>
                </div>
                {recipe.description && (
                    <RecipeDescription html={recipe.description} size="sm" lines={2} expandable={false} />
                )}
                <div className="flex flex-wrap gap-1">
                    {recipe.categories.map((category) => (
                        <Badge key={category} size="sm">
                            {category}
                        </Badge>
                    ))}
                </div>
                <div className="flex-1" />
                <div className="flex items-center gap-2">
                    <Text size="sm" variant="subtle" className="flex-1">
                        {recipe.installs.toLocaleString()} installs · {recipe.forks.toLocaleString()} forks
                    </Text>
                    <Button
                        size="sm"
                        variant="primary"
                        icon={ArrowDownTrayIcon}
                        loading={installing}
                        disabled={disabled}
                        onClick={onInstall}
                    >
                        Install
                    </Button>
                </div>
            </div>
        </li>
    );
}
