import { Callout } from '@fluxui-dev/react';
import { ExclamationTriangleIcon } from '@heroicons/react/24/outline';

const examples = [
    { url: 'http://raspberrypi.local:8000', note: 'hostname on your network' },
    { url: 'http://192.168.1.10:8000', note: 'IP address on your network' },
    { url: 'https://oxidepaper.example.com', note: 'VPS behind a reverse proxy' },
];

export default function ServerUrlHint({ appUrl }: { appUrl: string }) {
    return (
        <Callout variant="warning" icon={ExclamationTriangleIcon}>
            <Callout.Heading>Your device can't reach localhost</Callout.Heading>
            <Callout.Text>
                <code className="font-mono font-medium">APP_URL</code> is set to{' '}
                <code className="font-mono font-medium">{appUrl}</code>. Set it to an address your TRMNL can reach, for
                example:
            </Callout.Text>
            <ul className="space-y-1 text-sm">
                {examples.map(({ url, note }) => (
                    <li key={url}>
                        <code className="font-mono font-medium">{url}</code>{' '}
                        <span className="opacity-75">· {note}</span>
                    </li>
                ))}
            </ul>
            <Callout.Text>Then restart OxidePaper so the new address takes effect.</Callout.Text>
        </Callout>
    );
}
