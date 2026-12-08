// ===== _va_system @ 100000d68 size=104 =====

void _va_system(char *param_1)

{
  int iVar1;
  undefined1 uStack0000000000000000;
  char acStack_9d [133];
  long local_18;
  
  local_18 = *(long *)PTR____stack_chk_guard_1000040e8;
  _vsnprintf(acStack_9d,0x85,param_1,&uStack0000000000000000);
  iVar1 = _system(acStack_9d);
  if (*(long *)PTR____stack_chk_guard_1000040e8 != local_18) {
                    /* WARNING: Subroutine does not return */
    ___stack_chk_fail(iVar1);
  }
  return;
}


// ===== _finish @ 100000dd0 size=60 =====

void _finish(void)

{
  undefined *puVar1;
  int iVar2;
  
  _curs_set(1);
  puVar1 = PTR__stdscr_100004080;
  _wclear_NCURSES60(*(undefined8 *)PTR__stdscr_100004080);
  _wrefresh_NCURSES60(*(undefined8 *)puVar1);
  iVar2 = _resetty();
  _endwin_NCURSES60(iVar2);
                    /* WARNING: Subroutine does not return */
  _exit(0);
}


// ===== _c_die @ 100000e0c size=100 =====

void _c_die(char *param_1)

{
  undefined *puVar1;
  int iVar2;
  undefined1 uStack0000000000000000;
  
  _curs_set(1);
  puVar1 = PTR__stdscr_100004080;
  _wclear_NCURSES60(*(undefined8 *)PTR__stdscr_100004080);
  _wrefresh_NCURSES60(*(undefined8 *)puVar1);
  iVar2 = _resetty();
  _endwin_NCURSES60(iVar2);
  _vfprintf(*(FILE **)PTR____stderrp_1000040f0,param_1,&uStack0000000000000000);
                    /* WARNING: Subroutine does not return */
  _exit(0);
}


// ===== _usage @ 100000e70 size=228 =====

int _usage(void)

{
  int iVar1;
  
  _puts(" Usage: cmatrix -[abBcfhlsmVx] [-u delay] [-C color]");
  _puts(" -a: Asynchronous scroll");
  _puts(" -b: Bold characters on");
  _puts(" -B: All bold characters (overrides -b)");
  _puts(" -c: Use Japanese characters as seen in the original matrix. Requires appropriate fonts");
  _puts(" -f: Force the linux $TERM type to be on");
  _puts(" -l: Linux mode (uses matrix console font)");
  _puts(" -L: Lock mode (can be closed from another terminal)");
  _puts(" -o: Use old-style scrolling");
  _puts(" -h: Print usage and exit");
  _puts(" -n: No bold characters (overrides -b and -B, default)");
  _puts(" -s: \"Screensaver\" mode, exits on first keystroke");
  _puts(" -x: X window mode, use if your xterm is using mtx.pcf");
  _puts(" -V: Print version information and exit");
  _puts(" -u delay (0 - 10, default 4): Screen update delay");
  _puts(" -C [color]: Use this color for matrix (default green)");
  _puts(" -r: rainbow mode");
  iVar1 = _puts(" -m: lambda mode");
  return iVar1;
}


// ===== _version @ 100000f54 size=88 =====

int _version(void)

{
  int iVar1;
  
  _printf(" CMatrix version %s (compiled %s, %s)\n","2.0","14:36:28","Mar 27 2019");
  _puts("Email: abishekvashok@gmail.com");
  iVar1 = _puts("Web: https://github.com/abishekvashok/cmatrix");
  return iVar1;
}


// ===== _nmalloc @ 100000fac size=36 =====

void _nmalloc(size_t param_1)

{
  void *pvVar1;
  
  pvVar1 = _malloc(param_1);
  if (pvVar1 == (void *)0x0) {
                    /* WARNING: Subroutine does not return */
    _c_die("CMatrix: malloc: out of memory!");
  }
  return;
}


// ===== _var_init @ 100000fd0 size=576 =====

void _var_init(void)

{
  bool bVar1;
  uint uVar2;
  uint uVar3;
  undefined *puVar4;
  undefined *puVar5;
  int iVar6;
  int iVar7;
  undefined8 *puVar8;
  void *pvVar9;
  long lVar10;
  int iVar11;
  undefined4 *puVar12;
  size_t sVar13;
  ulong uVar14;
  long lVar15;
  
  if (_matrix != (undefined8 *)0x0) {
    _free((void *)*_matrix);
    _free(_matrix);
  }
  puVar5 = PTR__LINES_100004008;
  iVar7 = *(int *)PTR__LINES_100004008;
  uVar2 = iVar7 + 1;
  uVar14 = -(ulong)(uVar2 >> 0x1f) & 0xfffffff800000000 | (ulong)uVar2 << 3;
  puVar8 = _malloc(uVar14);
  puVar4 = PTR__COLS_100004000;
  if (puVar8 != (undefined8 *)0x0) {
    uVar3 = *(uint *)PTR__COLS_100004000;
    lVar15 = (long)(int)uVar3;
    _matrix = puVar8;
    pvVar9 = _malloc(uVar14 * lVar15);
    if (pvVar9 != (void *)0x0) {
      *puVar8 = pvVar9;
      if (0 < iVar7) {
        lVar10 = 0;
        do {
          ((long *)((long)_matrix + lVar10))[1] = *(long *)((long)_matrix + lVar10) + lVar15 * 8;
          lVar10 = lVar10 + 8;
        } while ((ulong)uVar2 * 8 + -8 != lVar10);
      }
      if (_length != (void *)0x0) {
        _free(_length);
        uVar3 = *(uint *)puVar4;
        lVar15 = (long)(int)uVar3;
      }
      uVar14 = (ulong)uVar3;
      sVar13 = lVar15 << 2;
      pvVar9 = _malloc(sVar13);
      if (pvVar9 != (void *)0x0) {
        _length = pvVar9;
        if (_spaces != (void *)0x0) {
          _free(_spaces);
          uVar14 = (ulong)*(int *)puVar4;
          sVar13 = uVar14 << 2;
        }
        pvVar9 = _malloc(sVar13);
        if (pvVar9 != (void *)0x0) {
          _spaces = pvVar9;
          if (_updates != (void *)0x0) {
            _free(_updates);
            uVar14 = (ulong)*(int *)puVar4;
            sVar13 = uVar14 << 2;
          }
          iVar7 = (int)uVar14;
          pvVar9 = _malloc(sVar13);
          puVar8 = _matrix;
          if (pvVar9 != (void *)0x0) {
            iVar11 = *(int *)puVar5;
            _updates = pvVar9;
            if (-1 < iVar11) {
              lVar15 = 0;
              do {
                if (0 < (int)uVar14) {
                  lVar10 = 0;
                  puVar12 = (undefined4 *)puVar8[lVar15];
                  do {
                    *puVar12 = 0xffffffff;
                    lVar10 = lVar10 + 2;
                    uVar14 = (ulong)*(int *)puVar4;
                    puVar12 = puVar12 + 4;
                  } while (lVar10 < (long)uVar14);
                  iVar11 = *(int *)puVar5;
                }
                iVar7 = (int)uVar14;
                bVar1 = lVar15 < iVar11;
                lVar15 = lVar15 + 1;
              } while (bVar1);
            }
            if (0 < iVar7) {
              lVar10 = 0;
              lVar15 = 0;
              do {
                iVar6 = _rand();
                iVar7 = *(int *)puVar5;
                iVar11 = 0;
                if (iVar7 != 0) {
                  iVar11 = iVar6 / iVar7;
                }
                *(int *)((long)_spaces + lVar15 * 4) = (iVar6 - iVar11 * iVar7) + 1;
                iVar6 = _rand();
                iVar11 = *(int *)puVar5 + -3;
                iVar7 = 0;
                if (iVar11 != 0) {
                  iVar7 = iVar6 / iVar11;
                }
                *(int *)((long)_length + lVar15 * 4) = (iVar6 - iVar7 * iVar11) + 3;
                *(undefined4 *)(_matrix[1] + lVar10) = 0x20;
                iVar7 = _rand();
                *(int *)((long)_updates + lVar15 * 4) = iVar7 % 3 + 1;
                lVar15 = lVar15 + 2;
                lVar10 = lVar10 + 0x10;
              } while ((int)lVar15 < *(int *)puVar4);
            }
            return;
          }
        }
      }
    }
  }
                    /* WARNING: Subroutine does not return */
  _c_die("CMatrix: malloc: out of memory!");
}


// ===== _sighandler @ 100001210 size=12 =====

void _sighandler(undefined4 param_1)

{
  _signal_status = param_1;
  return;
}


// ===== _resize_screen @ 10000121c size=224 =====

void _resize_screen(void)

{
  undefined *puVar1;
  undefined *puVar2;
  undefined *puVar3;
  int iVar4;
  char *pcVar5;
  uint uVar6;
  ushort local_38;
  ushort local_36;
  
  pcVar5 = _ttyname(0);
  if ((pcVar5 != (char *)0x0) && (iVar4 = _open(pcVar5,2), iVar4 != -1)) {
    iVar4 = _ioctl(iVar4,0x40087468);
    puVar1 = PTR__COLS_100004000;
    if (iVar4 != -1) {
      *(uint *)PTR__COLS_100004000 = (uint)local_36;
      puVar2 = PTR__LINES_100004008;
      uVar6 = (uint)local_38;
      if (local_38 < 0xb) {
        uVar6 = 10;
      }
      *(uint *)PTR__LINES_100004008 = uVar6;
      if (local_36 < 10) {
        *(undefined4 *)puVar1 = 10;
        local_36 = 10;
      }
      _resizeterm_NCURSES60(uVar6,local_36);
      puVar3 = PTR__stdscr_100004080;
      iVar4 = _wresize_NCURSES60(*(undefined8 *)PTR__stdscr_100004080,*(undefined4 *)puVar2,
                                 *(undefined4 *)puVar1);
      if (iVar4 == -1) {
                    /* WARNING: Subroutine does not return */
        _c_die("Cannot resize window!");
      }
      _var_init();
      _wclear_NCURSES60(*(undefined8 *)puVar3);
      _wrefresh_NCURSES60(*(undefined8 *)puVar3);
    }
  }
  return;
}


// ===== entry @ 1000012fc size=3912 =====

void entry(int param_1,char *param_2)

{
  int iVar1;
  int *piVar2;
  uint uVar3;
  bool bVar4;
  bool bVar5;
  bool bVar6;
  bool bVar7;
  bool bVar8;
  byte bVar9;
  undefined *puVar10;
  undefined *puVar11;
  bool bVar12;
  int iVar13;
  uint uVar14;
  int iVar15;
  BOOL BVar16;
  int iVar17;
  int iVar18;
  int iVar19;
  uint uVar20;
  time_t tVar21;
  ulong uVar22;
  undefined8 uVar23;
  void *pvVar24;
  undefined8 uVar25;
  short sVar26;
  long lVar27;
  long *plVar28;
  int iVar29;
  undefined4 uVar30;
  ulong uVar31;
  long lVar32;
  long *plVar33;
  size_t sVar34;
  size_t sVar35;
  long lVar36;
  long lVar37;
  int iVar38;
  long lVar39;
  ulong uVar40;
  char *pcVar41;
  int local_8c;
  uint local_80;
  int iStack_74;
  int local_6c;
  
  tVar21 = _time((time_t *)0x0);
  _srand((uint)tVar21);
  _setlocale(0,"");
  bVar5 = false;
  local_8c = 0;
  iVar38 = 0;
  bVar8 = false;
  local_80 = 0;
  bVar4 = false;
  bVar6 = false;
  bVar7 = false;
  *(undefined4 *)PTR__opterr_100004140 = 0;
  local_6c = 2;
  uVar14 = 4;
switchD_1000013b8_caseD_57:
  while( true ) {
    while( true ) {
      iVar13 = _getopt(param_1,param_2,"abBcfhlLnrosmxVu:C:");
      if (0x42 < iVar13) goto code_r0x0001000013ac;
      if (iVar13 != 0x42) break;
      iVar38 = 2;
    }
    if (iVar13 == -1) break;
    if (iVar13 == 0x3f) goto switchD_1000013b8_caseD_68;
  }
  iVar13 = -1;
  if (bVar8) {
    pcVar41 = _getenv("TERM");
    iVar15 = _strcmp("linux",pcVar41);
    iVar13 = 0;
    if (iVar15 != 0) {
      iVar13 = _setenv("TERM","linux",1);
    }
  }
  _initscr_NCURSES60(iVar13);
  _savetty();
  _nonl();
  _cbreak();
  _noecho();
  puVar11 = PTR__stdscr_100004080;
  _wtimeout(*(WINDOW **)PTR__stdscr_100004080,0);
  _leaveok(*(WINDOW **)puVar11,1);
  _curs_set(0);
  _signal(2);
  _signal(3);
  _signal(0x1c);
  _signal(0x12);
  if (_console != 0) {
                    /* WARNING: Subroutine does not return */
    _c_die(" Unable to use both \"setfont\" and \"consolechars\".\n");
  }
  BVar16 = _has_colors();
  if (BVar16 != 0) {
    _start_color_NCURSES60();
    iVar13 = _use_default_colors_NCURSES60();
    if (iVar13 == -1) {
      _init_pair_NCURSES60(0,0,0);
      sVar26 = 0;
    }
    else {
      _init_pair_NCURSES60(0,0xffffffff,0xffffffff);
      sVar26 = -1;
    }
    iVar13 = (int)sVar26;
    _init_pair_NCURSES60(2,2,iVar13);
    _init_pair_NCURSES60(7,7,iVar13);
    _init_pair_NCURSES60(1,1,iVar13);
    _init_pair_NCURSES60(6,6,iVar13);
    _init_pair_NCURSES60(5,5,iVar13);
    _init_pair_NCURSES60(4,4,iVar13);
    _init_pair_NCURSES60(3,3,iVar13);
  }
  if (bVar6) {
    iVar15 = 0x3000;
    iVar13 = 0x303f;
  }
  else {
    iVar13 = 0xd9;
    if (_console == 0 && _xwindow == 0) {
      iVar13 = 0x7b;
    }
    iVar15 = 0xa6;
    if (_console == 0 && _xwindow == 0) {
      iVar15 = 0x21;
    }
  }
  iVar13 = iVar13 - iVar15;
  uVar22 = _var_init();
  bVar6 = false;
  iStack_74 = 0;
  iVar1 = iVar13 + 8;
  uVar3 = local_80 ^ 1;
  goto LAB_10000179c;
code_r0x0001000013ac:
  switch(iVar13) {
  case 0x56:
    _version();
LAB_100001684:
                    /* WARNING: Subroutine does not return */
    _exit(0);
  case 0x57:
  case 0x58:
  case 0x59:
  case 0x5a:
  case 0x5b:
  case 0x5c:
  case 0x5d:
  case 0x5e:
  case 0x5f:
  case 0x60:
  case 100:
  case 0x65:
  case 0x67:
  case 0x69:
  case 0x6a:
  case 0x6b:
  case 0x70:
  case 0x71:
  case 0x74:
  case 0x76:
  case 0x77:
    break;
  case 0x61:
    local_8c = 1;
    break;
  case 0x62:
    bVar12 = iVar38 == 2;
    iVar38 = 1;
    if (bVar12) {
      iVar38 = 2;
    }
    break;
  case 99:
    bVar6 = true;
    break;
  case 0x66:
    bVar8 = true;
    break;
  case 0x68:
switchD_1000013b8_caseD_68:
    _usage();
    goto LAB_100001684;
  case 0x6c:
    _console = 1;
    break;
  case 0x6d:
    bVar7 = true;
    break;
  case 0x6e:
    iVar38 = -1;
    break;
  case 0x6f:
    local_80 = 1;
    break;
  case 0x72:
    bVar4 = true;
    break;
  case 0x73:
    bVar5 = true;
    break;
  case 0x75:
    uVar14 = _atoi(*(char **)PTR__optarg_100004138);
    break;
  case 0x78:
    _xwindow = 1;
    break;
  default:
    if (iVar13 == 0x43) {
      pcVar41 = *(char **)PTR__optarg_100004138;
      iVar13 = _strcasecmp(pcVar41,"green");
      local_6c = 2;
      if (iVar13 != 0) {
        iVar13 = _strcasecmp(pcVar41,"red");
        local_6c = 1;
        if (iVar13 != 0) {
          iVar13 = _strcasecmp(pcVar41,"blue");
          local_6c = 4;
          if (iVar13 != 0) {
            iVar13 = _strcasecmp(pcVar41,"white");
            local_6c = 7;
            if (iVar13 != 0) {
              iVar13 = _strcasecmp(pcVar41,"yellow");
              local_6c = 3;
              if (iVar13 != 0) {
                iVar13 = _strcasecmp(pcVar41,"cyan");
                local_6c = 6;
                if (iVar13 != 0) {
                  iVar13 = _strcasecmp(pcVar41,"magenta");
                  local_6c = 5;
                  if (iVar13 != 0) {
                    iVar13 = _strcasecmp(pcVar41,"black");
                    local_6c = 0;
                    if (iVar13 != 0) {
                    /* WARNING: Subroutine does not return */
                      _c_die(
                            " Invalid color selection\n Valid colors are green, red, blue, white, yellow, cyan, magenta and black.\n"
                            );
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
    else if (iVar13 == 0x4c) {
      _lock = 1;
    }
  }
  goto switchD_1000013b8_caseD_57;
LAB_10000179c:
  if (_signal_status == 2) {
    if (_lock != 1) goto LAB_1000021cc;
  }
  else if (_signal_status == 3 && _lock != 1) {
LAB_1000021cc:
                    /* WARNING: Subroutine does not return */
    _finish();
  }
  if (_signal_status == 0x1c) {
    _resize_screen(uVar22);
    _signal_status = 0;
  }
  if (_signal_status == 0x12 && _lock != 1) goto LAB_1000021cc;
  iVar29 = 1;
  if (iStack_74 < 4) {
    iVar29 = iStack_74 + 1;
  }
  iVar17 = _wgetch_NCURSES60(*(undefined8 *)puVar11);
  if (iVar17 != -1) {
    if (bVar5) {
      pvVar24 = _malloc(0);
      sVar34 = 0;
      do {
        sVar35 = sVar34 + 1;
        pvVar24 = _realloc(pvVar24,sVar35);
        *(char *)((long)pvVar24 + sVar34) = (char)iVar17;
        iVar17 = _wgetch_NCURSES60(*(undefined8 *)puVar11);
        sVar34 = sVar35;
      } while (iVar17 != -1);
      if (sVar35 != 0) {
        do {
          _ioctl(0,0x80017472);
          sVar35 = sVar35 - 1;
        } while (sVar35 != 0);
      }
      _free(pvVar24);
                    /* WARNING: Subroutine does not return */
      _finish();
    }
    if (iVar17 < 0x40) {
      if (iVar17 < 0x25) {
        if (iVar17 == 0x21) {
          local_6c = 1;
        }
        else if (iVar17 == 0x23) {
          local_6c = 3;
        }
        else {
          if (iVar17 != 0x24) goto LAB_1000019cc;
          local_6c = 4;
        }
      }
      else {
        if (iVar17 - 0x30U < 10) {
          uVar14 = iVar17 - 0x30U;
          goto LAB_1000019cc;
        }
        if (iVar17 == 0x25) {
          local_6c = 5;
        }
        else {
          if (iVar17 != 0x26) goto LAB_1000019cc;
          local_6c = 7;
        }
      }
LAB_1000019c8:
      bVar4 = false;
    }
    else if (iVar17 < 0x62) {
      if (iVar17 < 0x50) {
        if (iVar17 == 0x40) {
          local_6c = 2;
          goto LAB_1000019c8;
        }
        if (iVar17 == 0x42) {
          iVar38 = 2;
        }
        else if (iVar17 == 0x4c) {
          _lock = 1;
        }
      }
      else {
        if (iVar17 == 0x50) goto LAB_100001934;
        if (iVar17 == 0x5e) {
          local_6c = 6;
          goto LAB_1000019c8;
        }
        if (iVar17 == 0x61) {
          local_8c = 1 - local_8c;
        }
      }
    }
    else if (iVar17 < 0x70) {
      if (iVar17 == 0x62) {
        iVar38 = 1;
      }
      else if (iVar17 == 0x6d) {
        bVar7 = !bVar7;
      }
      else if (iVar17 == 0x6e) {
        iVar38 = 0;
      }
    }
    else if (iVar17 == 0x70) {
LAB_100001934:
      bVar6 = !bVar6;
    }
    else if (iVar17 == 0x72) {
      bVar4 = true;
    }
    else if ((iVar17 == 0x71) && (_lock != 1)) goto LAB_1000021cc;
  }
LAB_1000019cc:
  iVar17 = *(int *)PTR__COLS_100004000;
  if (0 < iVar17) {
    lVar36 = 0;
    do {
      lVar27 = _spaces;
      lVar39 = lVar36 * 8;
      if ((local_8c == 0 || *(int *)(_updates + lVar36 * 4) < iVar29) && !bVar6) {
        if (local_80 == 0) {
          piVar2 = (int *)(*_matrix + lVar36 * 8);
          if ((*piVar2 == -1) && (*(int *)(_matrix[1] + lVar39) == 0x20)) {
            if (*(int *)(_spaces + lVar36 * 4) < 1) {
              iVar19 = _rand();
              puVar10 = PTR__LINES_100004008;
              iVar18 = *(int *)PTR__LINES_100004008 + -3;
              iVar17 = 0;
              if (iVar18 != 0) {
                iVar17 = iVar19 / iVar18;
              }
              *(int *)(_length + lVar36 * 4) = (iVar19 - iVar17 * iVar18) + 3;
              iVar18 = _rand();
              iVar17 = 0;
              if (iVar13 != 0) {
                iVar17 = iVar18 / iVar13;
              }
              *(int *)(*_matrix + lVar39) = (iVar18 - iVar17 * iVar13) + iVar15;
              iVar19 = _rand();
              iVar17 = *(int *)puVar10;
              iVar18 = 0;
              if (iVar17 != 0) {
                iVar18 = iVar19 / iVar17;
              }
              iVar17 = (iVar19 - iVar18 * iVar17) + 1;
              lVar27 = _spaces;
            }
            else {
              *piVar2 = -1;
              iVar17 = *(int *)(lVar27 + lVar36 * 4) + -1;
            }
            *(int *)(lVar27 + lVar36 * 4) = iVar17;
          }
          iVar17 = *(int *)PTR__LINES_100004008;
          if (-1 < iVar17) {
            uVar22 = 0;
            bVar9 = 0;
            plVar28 = _matrix;
LAB_100001c68:
            do {
              uVar31 = (ulong)(int)uVar22;
              uVar40 = uVar31;
              if ((long)uVar31 <= (long)iVar17) {
                uVar40 = (long)iVar17;
              }
              lVar27 = uVar22 << 0x20;
              plVar33 = plVar28 + (int)uVar22;
              while ((*(int *)(plVar28[uVar31] + lVar39) == -1 ||
                     (*(int *)(plVar28[uVar31] + lVar39) == 0x20))) {
                uVar31 = uVar31 + 1;
                lVar27 = lVar27 + 0x100000000;
                uVar22 = (ulong)((int)uVar22 + 1);
                plVar33 = plVar33 + 1;
                if (uVar40 + 1 == uVar31) goto LAB_100001ddc;
              }
              lVar32 = lVar27 >> 0x1d;
              uVar40 = uVar31;
              if ((int)uVar31 <= iVar17) {
                lVar37 = -1;
                uVar40 = uVar22;
                do {
                  piVar2 = (int *)(*plVar33 + lVar36 * 8);
                  iVar18 = *piVar2;
                  iVar19 = (int)uVar40;
                  if ((iVar18 == -1) || (iVar18 == 0x20)) {
                    iVar18 = _rand();
                    plVar28 = _matrix;
                    iVar17 = 0;
                    if (iVar13 != 0) {
                      iVar17 = iVar18 / iVar13;
                    }
                    piVar2 = (int *)(*(long *)((long)_matrix + (lVar27 >> 0x1d)) + lVar36 * 8);
                    *piVar2 = (iVar18 - iVar17 * iVar13) + iVar15;
                    iVar17 = *(int *)(_length + lVar36 * 4);
                    *(undefined1 *)(piVar2 + 1) = 1;
                    if (!(bool)((int)lVar37 + 1 <= iVar17 & (bVar9 ^ 1))) {
                      *(undefined4 *)(*(long *)((long)plVar28 + lVar32) + lVar39) = 0x20;
                      *(undefined4 *)(*plVar28 + lVar39) = 0xffffffff;
                    }
                    uVar22 = (ulong)(iVar19 + 1);
                    iVar17 = *(int *)PTR__LINES_100004008;
                    bVar9 = 1;
                    if (iVar17 <= iVar19) goto LAB_100001ddc;
                    goto LAB_100001c68;
                  }
                  *(undefined1 *)(piVar2 + 1) = 0;
                  uVar40 = (ulong)(iVar19 + 1);
                  lVar27 = lVar27 + 0x100000000;
                  lVar37 = lVar37 + 1;
                  plVar33 = plVar33 + 1;
                } while ((long)(uVar31 + lVar37) < (long)iVar17);
              }
              *(undefined4 *)(*(long *)((long)plVar28 + lVar32) + lVar39) = 0x20;
              iVar17 = *(int *)PTR__LINES_100004008;
              uVar22 = uVar40;
            } while ((int)uVar40 <= iVar17);
          }
        }
        else {
          uVar20 = *(uint *)PTR__LINES_100004008;
          if (1 < (int)uVar20) {
            uVar22 = (ulong)uVar20 + 1;
            plVar28 = _matrix + ((ulong)uVar20 - 1);
            do {
              *(undefined4 *)(*plVar28 + lVar39) = *(undefined4 *)(plVar28[-1] + lVar39);
              uVar22 = uVar22 - 1;
              plVar28 = plVar28 + -1;
            } while (2 < uVar22);
          }
          iVar18 = _rand();
          lVar27 = _spaces;
          iVar17 = *(int *)(_matrix[1] + lVar39);
          if ((iVar17 == -1) || (iVar17 == 0x20)) {
            if (*(int *)(_spaces + lVar36 * 4) < 1) {
              iVar17 = _rand();
              if (iVar17 % 3 == 1) {
                iVar17 = 0;
              }
              else {
                iVar18 = _rand();
                iVar17 = 0;
                if (iVar13 != 0) {
                  iVar17 = iVar18 / iVar13;
                }
                iVar17 = (iVar18 - iVar17 * iVar13) + iVar15;
              }
              *(int *)(*_matrix + lVar39) = iVar17;
              iVar19 = _rand();
              iVar17 = *(int *)PTR__LINES_100004008;
              iVar18 = 0;
              if (iVar17 != 0) {
                iVar18 = iVar19 / iVar17;
              }
              iVar17 = (iVar19 - iVar18 * iVar17) + 1;
              lVar27 = _spaces;
            }
            else {
              *(undefined4 *)(*_matrix + lVar39) = 0x20;
              iVar17 = *(int *)(lVar27 + lVar36 * 4) + -1;
            }
            *(int *)(lVar27 + lVar36 * 4) = iVar17;
          }
          else {
            if (iVar17 == 0) {
              lVar27 = *_matrix;
              uVar30 = 1;
            }
            else {
              iVar19 = 0;
              if (iVar1 != 0) {
                iVar19 = iVar18 / iVar1;
              }
              if (iVar17 == 1 || iVar18 - iVar19 * iVar1 <= iVar13) {
                iVar18 = _rand();
                iVar17 = 0;
                if (iVar13 != 0) {
                  iVar17 = iVar18 / iVar13;
                }
                *(int *)(*_matrix + lVar39) = (iVar18 - iVar17 * iVar13) + iVar15;
                goto LAB_100001ddc;
              }
              lVar27 = *_matrix;
              uVar30 = 0x20;
            }
            *(undefined4 *)(lVar27 + lVar39) = uVar30;
          }
        }
      }
LAB_100001ddc:
      iVar17 = *(int *)PTR__LINES_100004008;
      if ((int)(local_80 + uVar3) <= iVar17) {
        uVar22 = (ulong)uVar3;
        do {
          _wmove(*(WINDOW **)puVar11,(local_80 - 1) + (int)uVar22,(int)lVar36);
          if (*(char *)(_matrix[uVar22] + lVar36 * 8 + 4) == '\x01' && !bVar4) {
            if (_console != 0 || _xwindow != 0) {
              _wattr_on_NCURSES60(*(undefined8 *)puVar11,0x400000,0);
            }
            _wattr_on_NCURSES60(*(undefined8 *)puVar11,0x700,0);
            if (iVar38 != 0) {
              _wattr_on_NCURSES60(*(undefined8 *)puVar11,0x200000,0);
            }
            iVar18 = *(int *)(_matrix[uVar22] + lVar39);
            if (iVar18 == 0) {
              uVar23 = *(undefined8 *)puVar11;
              if (_console == 0 && _xwindow == 0) {
                iVar18 = 0x26;
              }
              else {
                iVar18 = 0xb7;
              }
            }
            else {
              uVar23 = *(undefined8 *)puVar11;
            }
            _waddch_NCURSES60(uVar23,iVar18);
            _wattr_off_NCURSES60(*(undefined8 *)puVar11,0x700,0);
            if (iVar38 != 0) {
              _wattr_off_NCURSES60(*(undefined8 *)puVar11,0x200000,0);
            }
            if (_console != 0 || _xwindow != 0) {
              iVar18 = 0x400000;
              goto LAB_1000020a4;
            }
          }
          else {
            if (bVar4) {
              iVar18 = _rand();
              if ((uint)(iVar18 % 6) < 6) {
                local_6c = *(int *)(&DAT_1000024b4 + (ulong)(uint)(iVar18 % 6) * 4);
              }
            }
            iVar18 = local_6c << 8;
            _wattr_on_NCURSES60(*(undefined8 *)puVar11,iVar18,0);
            if (*(int *)(_matrix[uVar22] + lVar39) == 1) {
              if (iVar38 == 0) {
                _waddch_NCURSES60(*(undefined8 *)puVar11,0x7c);
                goto LAB_1000020a4;
              }
              _wattr_on_NCURSES60(*(undefined8 *)puVar11,0x200000,0);
              _waddch_NCURSES60(*(undefined8 *)puVar11,0x7c);
              uVar23 = *(undefined8 *)puVar11;
              uVar25 = 0x200000;
            }
            else {
              if (_console != 0 || _xwindow != 0) {
                _wattr_on_NCURSES60(*(undefined8 *)puVar11,0x400000,0);
              }
              if ((iVar38 == 2) ||
                 ((iVar38 == 1 && ((*(byte *)(_matrix[uVar22] + lVar39) & 1) == 0)))) {
                _wattr_on_NCURSES60(*(undefined8 *)puVar11,0x200000,0);
              }
              iVar19 = *(int *)(_matrix[uVar22] + lVar39);
              if (iVar19 == -1) {
                uVar23 = *(undefined8 *)puVar11;
                iVar19 = 0x20;
LAB_100002044:
                _waddch_NCURSES60(uVar23,iVar19);
              }
              else {
                uVar23 = *(undefined8 *)puVar11;
                if ((!bVar7) || (iVar19 == 0x20)) goto LAB_100002044;
                _waddnstr_NCURSES60(uVar23,s__10000262a,0xffffffff);
              }
              if ((iVar38 == 2) ||
                 ((iVar38 == 1 && ((*(byte *)(_matrix[uVar22] + lVar39) & 1) == 0)))) {
                _wattr_off_NCURSES60(*(undefined8 *)puVar11,0x200000,0);
              }
              if (_console == 0 && _xwindow == 0) goto LAB_1000020a4;
              uVar23 = *(undefined8 *)puVar11;
              uVar25 = 0x400000;
            }
            _wattr_off_NCURSES60(uVar23,uVar25,0);
LAB_1000020a4:
            _wattr_off_NCURSES60(*(undefined8 *)puVar11,iVar18,0);
          }
          uVar22 = uVar22 + 1;
        } while (iVar17 + uVar3 != uVar22);
      }
      lVar36 = lVar36 + 2;
      iVar17 = *(int *)PTR__COLS_100004000;
    } while ((int)lVar36 < iVar17);
  }
  if (_lock == 1) {
    iVar18 = *(int *)PTR__LINES_100004008 / 2;
    iVar17 = iVar17 / 2 + -10;
    _wmove(*(WINDOW **)puVar11,iVar18 + -1,iVar17);
    iVar19 = 0x14;
    do {
      _waddch_NCURSES60(*(undefined8 *)puVar11,0x20);
      iVar19 = iVar19 + -1;
    } while (iVar19 != 0);
    _wmove(*(WINDOW **)puVar11,iVar18,iVar17);
    _waddch_NCURSES60(*(undefined8 *)puVar11,0x20);
    _waddch_NCURSES60(*(undefined8 *)puVar11,0x20);
    _waddnstr_NCURSES60(*(undefined8 *)puVar11,"Computer locked.",0xffffffff);
    _waddch_NCURSES60(*(undefined8 *)puVar11,0x20);
    _waddch_NCURSES60(*(undefined8 *)puVar11,0x20);
    _wmove(*(WINDOW **)puVar11,iVar18 + 1,iVar17);
    iVar17 = 0x14;
    do {
      _waddch_NCURSES60(*(undefined8 *)puVar11,0x20);
      iVar17 = iVar17 + -1;
    } while (iVar17 != 0);
  }
  uVar20 = _napms(uVar14 * 10);
  uVar22 = (ulong)uVar20;
  iStack_74 = iVar29;
  goto LAB_10000179c;
}


// ===== ___stack_chk_fail @ 100002244 size=12 (thunk) =====
// ===== _atoi @ 100002250 size=12 (thunk) =====
// ===== _cbreak @ 10000225c size=12 (thunk) =====
// ===== _curs_set @ 100002268 size=12 (thunk) =====
// ===== _endwin$NCURSES60 @ 100002274 size=12 (thunk) =====
// ===== _exit @ 100002280 size=12 (thunk) =====
// ===== _free @ 10000228c size=12 (thunk) =====
// ===== _getenv @ 100002298 size=12 (thunk) =====
// ===== _getopt @ 1000022a4 size=12 (thunk) =====
// ===== _has_colors @ 1000022b0 size=12 (thunk) =====
// ===== _init_pair$NCURSES60 @ 1000022bc size=12 (thunk) =====
// ===== _initscr$NCURSES60 @ 1000022c8 size=12 (thunk) =====
// ===== _ioctl @ 1000022d4 size=12 (thunk) =====
// ===== _leaveok @ 1000022e0 size=12 (thunk) =====
// ===== _malloc @ 1000022ec size=12 (thunk) =====
// ===== _napms @ 1000022f8 size=12 (thunk) =====
// ===== _noecho @ 100002304 size=12 (thunk) =====
// ===== _nonl @ 100002310 size=12 (thunk) =====
// ===== _open @ 10000231c size=12 (thunk) =====
// ===== _printf @ 100002328 size=12 (thunk) =====
// ===== _puts @ 100002334 size=12 (thunk) =====
// ===== _rand @ 100002340 size=12 (thunk) =====
// ===== _realloc @ 10000234c size=12 (thunk) =====
// ===== _resetty @ 100002358 size=12 (thunk) =====
// ===== _resizeterm$NCURSES60 @ 100002364 size=12 (thunk) =====
// ===== _savetty @ 100002370 size=12 (thunk) =====
// ===== _setenv @ 10000237c size=12 (thunk) =====
// ===== _setlocale @ 100002388 size=12 (thunk) =====
// ===== _signal @ 100002394 size=12 (thunk) =====
// ===== _srand @ 1000023a0 size=12 (thunk) =====
// ===== _start_color$NCURSES60 @ 1000023ac size=12 (thunk) =====
// ===== _strcasecmp @ 1000023b8 size=12 (thunk) =====
// ===== _strcmp @ 1000023c4 size=12 (thunk) =====
// ===== _system @ 1000023d0 size=12 (thunk) =====
// ===== _time @ 1000023dc size=12 (thunk) =====
// ===== _ttyname @ 1000023e8 size=12 (thunk) =====
// ===== _use_default_colors$NCURSES60 @ 1000023f4 size=12 (thunk) =====
// ===== _vfprintf @ 100002400 size=12 (thunk) =====
// ===== _vsnprintf @ 10000240c size=12 (thunk) =====
// ===== _waddch$NCURSES60 @ 100002418 size=12 (thunk) =====
// ===== _waddnstr$NCURSES60 @ 100002424 size=12 (thunk) =====
// ===== _wattr_off$NCURSES60 @ 100002430 size=12 (thunk) =====
// ===== _wattr_on$NCURSES60 @ 10000243c size=12 (thunk) =====
// ===== _wclear$NCURSES60 @ 100002448 size=12 (thunk) =====
// ===== _wgetch$NCURSES60 @ 100002454 size=12 (thunk) =====
// ===== _wmove @ 100002460 size=12 (thunk) =====
// ===== _wrefresh$NCURSES60 @ 10000246c size=12 (thunk) =====
// ===== _wresize$NCURSES60 @ 100002478 size=12 (thunk) =====
// ===== _wtimeout @ 100002484 size=12 (thunk) =====
