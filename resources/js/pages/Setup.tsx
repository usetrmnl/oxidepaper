import { Button, Callout, Card, Heading, Text } from '@fluxui-dev/react';
import { ExclamationTriangleIcon } from '@heroicons/react/24/outline';
import { useForm } from '@inertiajs/react';
import { type FC, type ReactNode, useState } from 'react';
import { PasswordFields, TimezoneField } from '@/components/GeneralSettingsFields';
import { OxidePaperLogo } from '@/components/OxidePaperBrand';
import ServerUrlHint from '@/components/ServerUrlHint';
import { browserTimezone } from '@/lib/timezones';
import type { GeneralSettings, PasswordForm, SetupStep } from '@/types/settings';

interface Props {
    settings: GeneralSettings;
    steps: SetupStep[];
    first_run: boolean;
    app_url: string;
}

interface StepProps {
    settings: GeneralSettings;
    appUrl: string;
    footer: (actions: { processing: boolean; disabled?: boolean; submit: () => void }) => ReactNode;
}

// Each step saves to `PUT /setup/{step}`; the server then sends back only the steps still pending.
const stepViews: Record<SetupStep, { title: string; Component: FC<StepProps> }> = {
    password: { title: 'Admin password', Component: PasswordStep },
    timezone: { title: 'Timezone', Component: TimezoneStep },
    server_url: { title: 'Server address', Component: ServerUrlStep },
};

export default function Setup({ settings, steps, first_run, app_url }: Props) {
    const [started, setStarted] = useState(false);
    // Kept across the visits between steps, so the counter doesn't restart after every save.
    const [total] = useState(steps.length + 1);
    const current = steps[0];
    const position = started ? total - steps.length + 1 : 1;
    const { title, Component } = stepViews[current];

    return (
        <div className="flex min-h-dvh items-center justify-center bg-zinc-50 p-6 text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100">
            <Card className="w-full max-w-md space-y-6">
                <div className="flex flex-col items-center gap-3 text-center">
                    <OxidePaperLogo className="size-10" />
                    <Text variant="subtle">
                        Step {position} of {total}
                    </Text>
                </div>

                {started ? (
                    <div className="space-y-4">
                        <Heading size="lg" level={1}>
                            {title}
                        </Heading>
                        <Component
                            key={current}
                            settings={settings}
                            appUrl={app_url}
                            footer={({ processing, disabled, submit }) => (
                                <div className="flex justify-between gap-2">
                                    {position === 2 ? (
                                        <Button variant="ghost" onClick={() => setStarted(false)}>
                                            Back
                                        </Button>
                                    ) : (
                                        <span />
                                    )}
                                    <Button variant="primary" loading={processing} disabled={disabled} onClick={submit}>
                                        {steps.length === 1 ? 'Finish setup' : 'Continue'}
                                    </Button>
                                </div>
                            )}
                        />
                    </div>
                ) : (
                    <>
                        <div className="space-y-2 text-center">
                            <Heading size="lg" level={1}>
                                {first_run ? 'Welcome to OxidePaper' : 'OxidePaper has something new'}
                            </Heading>
                            <Text variant="subtle">
                                {first_run
                                    ? "Let's get started by setting defaults. You can change them later in Settings."
                                    : 'There are a few new settings to set up. You can change them later in Settings.'}
                            </Text>
                        </div>
                        <div className="flex justify-end">
                            <Button variant="primary" onClick={() => setStarted(true)}>
                                Get started
                            </Button>
                        </div>
                    </>
                )}
            </Card>
        </div>
    );
}

function PasswordStep({ settings, footer }: StepProps) {
    const form = useForm<PasswordForm>({
        require_password: true,
        password: null,
        password_confirmation: null,
        current_password: null,
    });
    const passwordMissing = form.data.require_password && !settings.password_protected && !form.data.password;

    return (
        <>
            <PasswordFields settings={settings} data={form.data} errors={form.errors} setData={form.setData} />
            {!form.data.require_password && (
                <Callout variant="warning" icon={ExclamationTriangleIcon}>
                    <Callout.Heading>OxidePaper will be open to anyone</Callout.Heading>
                    <Callout.Text>
                        Without a password, anyone who can reach this server can change your devices and screens. Only
                        turn it off on a network you trust.
                    </Callout.Text>
                </Callout>
            )}
            {footer({
                processing: form.processing,
                disabled: passwordMissing,
                submit: () => form.put('/setup/password', { preserveState: true }),
            })}
        </>
    );
}

function TimezoneStep({ settings, footer }: StepProps) {
    const form = useForm({
        timezone: settings.timezone === 'UTC' ? browserTimezone() : settings.timezone,
    });

    return (
        <>
            <TimezoneField data={form.data} errors={form.errors} setData={form.setData} />
            {footer({
                processing: form.processing,
                submit: () => form.put('/setup/timezone', { preserveState: true }),
            })}
        </>
    );
}

function ServerUrlStep({ appUrl, footer }: StepProps) {
    const form = useForm({});

    return (
        <>
            <ServerUrlHint appUrl={appUrl} />
            {footer({
                processing: form.processing,
                submit: () => form.put('/setup/server-url', { preserveState: true }),
            })}
        </>
    );
}
