'use client';

import React from 'react';
import { Lock } from 'lucide-react';
import { useApp } from '@/app/providers';
import { REGTEST_EXPLORER_URL, TESTNET_EXPLORER_URL } from '@/lib/network-links';
import { Button, Card, CardContent } from '@/components/ui/primitives';

/**
 * Halaman "Mainnet belum diluncurkan" (bukan 404): mainnet tidak punya deployment sendiri, jadi entri Mainnet di
 * switcher header (semua deployment regtest dan testnet) mengarah ke SINI, rute internal `/mainnet-segera/`, bukan
 * ke subdomain eksternal yang belum ada (keputusan pencipta 30 November 2026).
 */
export default function MainnetSegeraPage() {
  const { t } = useApp();

  return (
    <div className="py-16 flex justify-center">
      <Card className="max-w-md w-full text-center">
        <CardContent className="pt-8 pb-8 space-y-4">
          <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-slate-100 dark:bg-slate-800 text-emerald-600 dark:text-emerald-400">
            <Lock className="h-6 w-6" />
          </div>
          <div className="space-y-1">
            <h1 className="text-lg font-bold text-slate-900 dark:text-slate-100">
              {t('mainnetLockedTitle')}
            </h1>
            <p className="text-xs text-slate-500 dark:text-slate-400 leading-relaxed">
              {t('mainnetLockedBody')}
            </p>
          </div>
          <div className="pt-2 flex flex-col sm:flex-row items-center justify-center gap-2">
            <Button asChild>
              <a href={TESTNET_EXPLORER_URL}>{t('mainnetLockedBackTestnet')}</a>
            </Button>
            <Button asChild variant="outline">
              <a href={REGTEST_EXPLORER_URL}>{t('mainnetLockedBackRegtest')}</a>
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
