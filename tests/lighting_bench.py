"""Measure the same Solstice material edits with all viewport lighting active."""
from pathlib import Path
import os,runpy
os.environ['VELA_BENCH_LIGHT']='1'
runpy.run_path(str(Path(__file__).with_name('surface_bench.py')),run_name='__main__')
