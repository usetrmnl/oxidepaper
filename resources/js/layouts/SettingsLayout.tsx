import { Heading, Navbar, Text } from '@fluxui-dev/react';
import type { ReactNode } from 'react';

export default function SettingsLayout({ children }: { children: ReactNode }) {
    return (
        <div className="space-y-8">
            <div className="space-y-4">
                <div>
                    <Heading size="xl" level={1} className="text-4xl font-bold tracking-tight">
                        Settings
                    </Heading>
                    <Text variant="subtle">How this server is set up and protected.</Text>
                </div>

                <Navbar aria-label="Settings" className="border-b border-zinc-200 dark:border-zinc-700">
                    <Navbar.Item href="/settings/general">General</Navbar.Item>
                    <Navbar.Item href="/settings/security">Security</Navbar.Item>
                    <Navbar.Item href="/settings/api-tokens">API tokens</Navbar.Item>
                </Navbar>
            </div>

            {children}
        </div>
    );
}
