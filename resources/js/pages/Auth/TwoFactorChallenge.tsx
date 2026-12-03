import { Button, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { Form } from '@inertiajs/react';
import { OxidePaperLogo } from '@/components/OxidePaperBrand';

export default function TwoFactorChallenge() {
    return (
        <div className="flex min-h-dvh items-center justify-center bg-zinc-50 p-6 text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100">
            <Card className="w-full max-w-sm space-y-6">
                <div className="flex flex-col items-center gap-3 text-center">
                    <OxidePaperLogo className="size-10" />
                    <Heading size="lg" level={1}>
                        Two-factor authentication
                    </Heading>
                    <Text variant="subtle">
                        Enter the code from your authenticator app, or one of your recovery codes.
                    </Text>
                </div>
                <Form action="/two-factor-challenge" method="post" resetOnError className="space-y-4">
                    {({ processing, errors }) => (
                        <>
                            <Input
                                name="code"
                                label="Code"
                                inputMode="text"
                                autoComplete="one-time-code"
                                autoCapitalize="none"
                                spellCheck={false}
                                autoFocus
                                error={errors.code}
                            />
                            <Button type="submit" variant="primary" loading={processing} className="w-full">
                                Log in
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
        </div>
    );
}
