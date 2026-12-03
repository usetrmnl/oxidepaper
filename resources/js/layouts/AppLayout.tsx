import { Brand, Header, Main, Navbar, Sidebar, Spacer } from '@fluxui-dev/react';
import {
    ArrowRightStartOnRectangleIcon,
    Bars3Icon,
    Cog6ToothIcon,
    RectangleStackIcon,
    Squares2X2Icon,
} from '@heroicons/react/24/outline';
import { router, usePage } from '@inertiajs/react';
import { TrmnlIcon } from '@/components/TrmnlIcon';
import type { ReactNode } from 'react';
import { OxidePaperLogo, OxidePaperWordmark } from '@/components/OxidePaperBrand';

const brand = {
    logo: <OxidePaperLogo className="size-8 text-black dark:text-white" />,
    logoClassName: 'size-8 rounded-md',
    name: <OxidePaperWordmark className="ml-1 block h-6.5 w-auto text-black dark:text-white" />,
};

export default function AppLayout({ children }: { children: ReactNode }) {
    const { props, url } = usePage<{ can_log_out: boolean }>();
    const { can_log_out } = props;
    const inSettings = url.split(/[?#]/)[0].startsWith('/settings');
    const logOut = () => router.post('/logout');

    return (
        <div className="min-h-dvh bg-zinc-50 text-zinc-900 antialiased dark:bg-zinc-900 dark:text-zinc-100">
            <Header container className="border-b border-zinc-200 bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-900">
                <Sidebar.Toggle className="lg:hidden" icon={Bars3Icon} inset="left" aria-label="Open navigation" />

                <Brand href="/" {...brand} />

                <Navbar aria-label="Primary" className="-mb-px max-lg:hidden">
                    <Navbar.Item href="/" icon={Squares2X2Icon}>
                        Dashboard
                    </Navbar.Item>
                    <Navbar.Item href="/devices" icon={TrmnlIcon}>
                        Devices
                    </Navbar.Item>
                    <Navbar.Item href="/screens" icon={RectangleStackIcon}>
                        Screens
                    </Navbar.Item>
                </Navbar>

                <Spacer />

                <Navbar aria-label="Account" className="-mb-px max-lg:hidden">
                    <Navbar.Item href="/settings/general" icon={Cog6ToothIcon} current={inSettings}>
                        Settings
                    </Navbar.Item>
                    {can_log_out && (
                        <Navbar.Item icon={ArrowRightStartOnRectangleIcon} onClick={logOut}>
                            Log out
                        </Navbar.Item>
                    )}
                </Navbar>
            </Header>

            <Sidebar
                sticky
                collapsible="mobile"
                className="w-72 border-r border-zinc-200 bg-zinc-50 lg:hidden dark:border-zinc-700 dark:bg-zinc-900"
            >
                <Sidebar.Header>
                    <Sidebar.Brand href="/" {...brand} />
                    <Sidebar.Collapse />
                </Sidebar.Header>

                <Sidebar.Nav aria-label="Primary">
                    <Sidebar.Item href="/" icon={Squares2X2Icon}>
                        Dashboard
                    </Sidebar.Item>
                    <Sidebar.Item href="/devices" icon={TrmnlIcon}>
                        Devices
                    </Sidebar.Item>
                    <Sidebar.Item href="/screens" icon={RectangleStackIcon}>
                        Screens
                    </Sidebar.Item>
                    <Sidebar.Item href="/settings/general" icon={Cog6ToothIcon} current={inSettings}>
                        Settings
                    </Sidebar.Item>
                    {can_log_out && (
                        <Sidebar.Item icon={ArrowRightStartOnRectangleIcon} onClick={logOut}>
                            Log out
                        </Sidebar.Item>
                    )}
                </Sidebar.Nav>
            </Sidebar>

            <Main container>{children}</Main>
        </div>
    );
}
