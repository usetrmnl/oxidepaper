import { Button, Card, Heading, modal, Text } from '@fluxui-dev/react';
import { CommandLineIcon, Squares2X2Icon } from '@heroicons/react/24/outline';
import { useState, type ComponentType, type ReactNode, type SVGProps } from 'react';
import RecipeCatalogModal from '@/components/RecipeCatalogModal';
import TrmnlpInstructions from '@/components/TrmnlpInstructions';
import AppLayout from '@/layouts/AppLayout';
import { deviceName, type Device } from '@/types/device';

interface Props {
    device: Device | null;
    server_url: string;
}

export default function Create({ device, server_url }: Props) {
    const [showTrmnlp, setShowTrmnlp] = useState(false);

    return (
        <div className="max-w-4xl space-y-6">
            <div>
                <Heading size="xl" level={1}>
                    New screen
                </Heading>
                <Text variant="subtle">
                    {device
                        ? `The recipe will be added to the end of ${deviceName(device)}'s screens.`
                        : 'Screens are TRMNL recipes. Write your own or start from one the community shares.'}
                </Text>
            </div>

            <div className="grid gap-4 sm:grid-cols-2">
                <Option
                    icon={CommandLineIcon}
                    title="Develop with trmnlp"
                    description="Write a recipe on your computer, preview it locally, and push it here."
                    active={showTrmnlp}
                    onClick={() => setShowTrmnlp(true)}
                />
                <Option
                    icon={Squares2X2Icon}
                    title="Import from TRMNL catalog"
                    description="Browse the recipes TRMNL users share and install one."
                    onClick={() => modal('recipe-catalog').open()}
                />
            </div>

            {showTrmnlp && (
                <Card className="space-y-6">
                    <Heading size="lg">Develop with trmnlp</Heading>
                    <TrmnlpInstructions serverUrl={server_url} />
                </Card>
            )}

            <Button variant="ghost" href={device ? `/devices/${device.id}` : '/screens'}>
                Cancel
            </Button>

            <RecipeCatalogModal deviceId={device?.id ?? null} />
        </div>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

interface OptionProps {
    icon: ComponentType<SVGProps<SVGSVGElement>>;
    title: string;
    description: string;
    active?: boolean;
    onClick: () => void;
}

function Option({ icon: Icon, title, description, active = false, onClick }: OptionProps) {
    return (
        <button
            type="button"
            onClick={onClick}
            aria-pressed={active}
            className={`flex flex-col items-start gap-3 rounded-lg border bg-white p-6 text-left transition hover:border-zinc-400 dark:bg-zinc-800 dark:hover:border-zinc-500 ${
                active ? 'border-zinc-900 dark:border-zinc-100' : 'border-zinc-200 dark:border-zinc-700'
            }`}
        >
            <Icon className="size-8 text-zinc-500" />
            <Heading level={2}>{title}</Heading>
            <Text variant="subtle">{description}</Text>
        </button>
    );
}
