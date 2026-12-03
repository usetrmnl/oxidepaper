import { Button, Callout, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { ShieldCheckIcon } from '@heroicons/react/24/outline';
import { Form, router, usePage } from '@inertiajs/react';
import type { TwoFactorSettings } from '@/types/settings';

export function TwoFactorSection({ twoFactor }: { twoFactor: TwoFactorSettings }) {
    return (
        <section className="space-y-4">
            <Heading level={2}>Two-factor authentication</Heading>
            {!twoFactor.available ? (
                <Text variant="subtle">Require a password above to turn on two-factor authentication.</Text>
            ) : twoFactor.enabled ? (
                <Enabled recoveryCodesLeft={twoFactor.recovery_codes_left ?? 0} />
            ) : twoFactor.setup ? (
                <Setup setup={twoFactor.setup} />
            ) : (
                <>
                    <Text variant="subtle">
                        After the password, also ask for a code from an authenticator app on your phone.
                    </Text>
                    <Button onClick={() => router.post('/settings/two-factor', {}, { preserveScroll: true })}>
                        Turn on
                    </Button>
                </>
            )}
        </section>
    );
}

export function OtherDevicesSection() {
    return (
        <section className="space-y-4">
            <Heading level={2}>Other devices</Heading>
            <Text variant="subtle">
                Log out every other browser that’s logged in as the admin. API tokens keep working.
            </Text>
            <Form
                action="/settings/other-sessions"
                method="delete"
                resetOnSuccess
                options={{ preserveScroll: true }}
                className="flex items-end gap-2"
            >
                {({ processing, errors }) => (
                    <>
                        <Input
                            type="password"
                            name="password"
                            label="Password"
                            autoComplete="current-password"
                            error={errors.password}
                            className="flex-1"
                        />
                        <Button type="submit" loading={processing}>
                            Log out other devices
                        </Button>
                    </>
                )}
            </Form>
        </section>
    );
}

function Setup({ setup }: { setup: NonNullable<TwoFactorSettings['setup']> }) {
    return (
        <Card className="space-y-6">
            <Text>
                Scan this QR code with your authenticator app, or enter the setup key by hand. Then enter the code it
                shows.
            </Text>
            <div className="flex flex-wrap items-center gap-6">
                {/* The server renders this SVG from the pending secret. */}
                <div
                    className="size-44 shrink-0 overflow-hidden rounded-lg bg-white [&_svg]:block [&_svg]:size-full"
                    dangerouslySetInnerHTML={{ __html: setup.qr_code }}
                />
                <div className="space-y-1">
                    <Text variant="subtle">Setup key</Text>
                    <code className="font-mono break-all select-all">{setup.key}</code>
                </div>
            </div>
            <Form
                action="/settings/two-factor/confirmation"
                method="post"
                resetOnError
                options={{ preserveScroll: true }}
                className="flex items-end gap-2"
            >
                {({ processing, errors }) => (
                    <>
                        <Input
                            name="code"
                            label="Code"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            error={errors.code}
                            className="flex-1"
                        />
                        <Button type="submit" variant="primary" loading={processing}>
                            Confirm
                        </Button>
                        <Button
                            variant="ghost"
                            onClick={() => router.delete('/settings/two-factor', { preserveScroll: true })}
                        >
                            Cancel
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}

function Enabled({ recoveryCodesLeft }: { recoveryCodesLeft: number }) {
    const { recovery_codes } = usePage().flash;

    return (
        <div className="space-y-4">
            <Callout icon={ShieldCheckIcon} color="green">
                <Callout.Heading>Two-factor authentication is on.</Callout.Heading>
                <Callout.Text>
                    Logging in asks for a code from your authenticator app. {recoveryCodesLeft} recovery{' '}
                    {recoveryCodesLeft === 1 ? 'code' : 'codes'} left.
                </Callout.Text>
            </Callout>

            {Array.isArray(recovery_codes) && (
                <Card className="space-y-4">
                    <Text>
                        Copy these recovery codes now and keep them somewhere safe. They won’t be shown again, and each
                        one logs you in once if you lose your phone.
                    </Text>
                    <ul className="grid grid-cols-2 gap-2 font-mono select-all">
                        {recovery_codes.map((code) => (
                            <li key={String(code)}>{String(code)}</li>
                        ))}
                    </ul>
                </Card>
            )}

            <div className="flex flex-wrap gap-2">
                <Button
                    onClick={() => router.post('/settings/two-factor/recovery-codes', {}, { preserveScroll: true })}
                >
                    Generate new recovery codes
                </Button>
                <Button
                    variant="danger"
                    onClick={() => router.delete('/settings/two-factor', { preserveScroll: true })}
                >
                    Turn off
                </Button>
            </div>
        </div>
    );
}
