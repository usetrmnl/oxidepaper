import { Heading, Link, Text } from '@fluxui-dev/react';
import type { ReactNode } from 'react';
import CopyableCommand from '@/components/CopyableCommand';

interface Props {
    serverUrl: string;
    /** The recipe to edit; without one, the steps start a new recipe. */
    recipe?: { trmnlpId: string; name: string };
}

/** The commands that create or edit a recipe with trmnlp and push it to this server. */
export default function TrmnlpInstructions({ serverUrl, recipe }: Props) {
    const directory = recipe ? directoryName(recipe.name) : 'my_recipe';

    return (
        <ol className="space-y-6">
            <Step number={1} title="Install trmnlp">
                <CopyableCommand>gem install trmnl_preview</CopyableCommand>
            </Step>
            <Step
                number={2}
                title="Log in to this server"
                description={
                    <>
                        Paste an API token when asked. Create one under{' '}
                        <Link href="/settings/api-tokens">Settings → API tokens</Link>.
                    </>
                }
            >
                <CopyableCommand>{`trmnlp login --server ${serverUrl}`}</CopyableCommand>
            </Step>
            {recipe ? (
                <>
                    <Step number={3} title="Clone this recipe and preview it locally">
                        <CopyableCommand>{`trmnlp clone ${directory} ${recipe.trmnlpId}\ncd ${directory}\ntrmnlp serve`}</CopyableCommand>
                    </Step>
                    <Step
                        number={4}
                        title="Push your changes"
                        description="Each push replaces this recipe’s templates and settings here; its configuration is kept. Pull fetches the latest back."
                    >
                        <CopyableCommand>trmnlp push</CopyableCommand>
                    </Step>
                </>
            ) : (
                <>
                    <Step number={3} title="Create a recipe and preview it locally">
                        <CopyableCommand>{`trmnlp init ${directory}\ncd ${directory}\ntrmnlp serve`}</CopyableCommand>
                    </Step>
                    <Step
                        number={4}
                        title="Push it"
                        description="The first push creates the screen here. Push again after each change; pull fetches it back."
                    >
                        <CopyableCommand>trmnlp push</CopyableCommand>
                    </Step>
                </>
            )}
        </ol>
    );
}

/** A shell-safe project directory named after the recipe. */
function directoryName(name: string): string {
    const slug = name
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '_')
        .replace(/^_+|_+$/g, '');

    return slug || 'my_recipe';
}

interface StepProps {
    number: number;
    title: string;
    description?: ReactNode;
    children: ReactNode;
}

function Step({ number, title, description, children }: StepProps) {
    return (
        <li className="flex gap-4">
            <span className="flex size-7 shrink-0 items-center justify-center rounded-full bg-zinc-200 text-sm font-medium dark:bg-zinc-700">
                {number}
            </span>
            <div className="min-w-0 flex-1 space-y-2">
                <Heading level={3}>{title}</Heading>
                {description && <Text variant="subtle">{description}</Text>}
                {children}
            </div>
        </li>
    );
}
