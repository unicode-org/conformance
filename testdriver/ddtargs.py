# Process command line arguments for running DDT

# Args expected with examples
#  test_type: collation, decimal_fmt, etc.
#  exec: node, rust, cpp, java, custom
#  cldr_version: 41
#  icu_version: 71.1
#  args: additional arguments for custom

#  Options for multiprocessing / threading
#  parallel: exec, cpus, none
#  infolder:
#  outfolder:
#  noverify

#  Option for running tests with executor instance:
#  exec_mode:
#    one_test: each test item launches an exector (slow, safe)
#    multi_test: run a single executor instance taking multiple tests
#      faster but not hermetically isolated

import argparse
import logging
import sys

class DdtOptions():
  def __init__(self):
    self.test_data_path = 'testData'
    self.test_output_path = 'testOutput'
    self.test_report_path = 'testReports'

    self.parallel_mode = None  # For each exec or using N CPUs?
    self.exec_mode = 'one_test'  # Default. 'multi_test

type_options = ['cldr_decimal_fmt', 'collation', 'currency_fmt', 'datetime_fmt',
                'decimal_fmt', 'display_names',
                'number_fmt', 'lang_names', 'likely_subtags', 'list_fmt',
                'message_fmt2', 'rdt_fmt', 'plural_rules',
                'segmenter',
                'ALL']

# Note that spaces in an executor name are replaced by '_' here.
# component_count is an option to sort by number of test types present in test output, with largest cout at the left
# TODO: when a new platform is added, put it in this option list.
platform_order_options = ['alphabetic', 'component_count', 'ICU4C', 'ICU4J', 'ICU4X', 'NodeJS', 'Dart_Web', 'Dart_Native']

class DdtArgs():
  def __init__(self, args):
    self.options = None  # A simple namespace with each field

    self.parser = argparse.ArgumentParser(
        description='Process DDT Test Driver arguments')

    setCommonArgs(self.parser)

    self.parser.add_argument('--log',
                             default='WARNING',
                             help='logging level')

    self.parser.add_argument(
        '--start_test', default=0,
        help='number of tests to skip at start of the test data')

    self.parser.add_argument(
        '--per_execution', default=1,
        help='How many tests are run in each invocation of an executor')

    # For handling verification
    self.parser.add_argument('--verifyonly', default=None)
    self.parser.add_argument('--noverify', default=None)  #
    self.parser.add_argument('--custom_verifier', default=None)  #

    self.parser.add_argument(
        '--run_serial', default=None,
        help='Set if execution should be done serially. Parallel is the default.')

    self.options = self.parser.parse_args(args)

  def parse(self):
    return self.options

  def getOptions(self):
    return self.options


class VerifyArgs():
  def __init__(self, args):
    self.parser = argparse.ArgumentParser(
        description='Process DDT Verifier arguments')

    setCommonArgs(self.parser)

    # Specific for verifier
    self.parser.add_argument(
        '--verify_all', action='store_true',
        help='Verify all available report files',
        default=None)

    self.parser.add_argument('--log',
                             default='WARNING',
                             help='logging level')

    self.parser.add_argument(
        '--summary_only', action='store_true',
        help='Flag to create summaries from current reports',
        default=None)

    self.parser.add_argument('--test_verifier',
                             help='Flag to run in test mode', default=None)

    self.parser.add_argument('--run_serial', default=None,
                             help='Set if execution should be done serially. Parallel is the default.')

    # Order the output columns
    self.parser.add_argument(
        '--platform_order',
        action='extend', nargs='*',
        choices=platform_order_options,
        help='The order of the platforms in the Summary dashboard, e.g., NodeJS ICU4X Dart_Web',
        default=None)

    self.options = self.parser.parse_args(args)

    return

  def getOptions(self):
    return self.options


# Set up arguments common to both testDriver and verifier
def setCommonArgs(parser):

  # What data and executor(s) to run verify
  parser.add_argument('--test_type', '--type', '-t', '--test',
                      action='extend', nargs='*',
                      choices=type_options)
  # All more than one item in exec list
  parser.add_argument('--exec', action='extend', nargs='*',
                      help='Execution platforms') #, default='ALL')

  parser.add_argument('--environment', help="Environment variables, e.g., 'a=x;b=y'")

  # TODO: are these being used? How?
  parser.add_argument('--icu', default='LATEST')
  parser.add_argument('--cldr', default='LATEST')

  # Location of the data files
  parser.add_argument(
      '--file_base', default="",
      help='Base directory for input, output, and report paths')
  parser.add_argument('--input_path', default='testData')
  parser.add_argument('--output_path', default='testOutput')
  parser.add_argument('--output_name', default=None, nargs='?', const=None)
  parser.add_argument('--report_path', default='testReports')

  parser.add_argument('--exec_mode', default='one_test')
  parser.add_argument('--parallel_mode', default=None)
  parser.add_argument('--run_limit', default=None)

  # Arguments for setting versions of executors
  parser.add_argument('--node_version', default='node')  # Sets the version of node to test
  parser.add_argument('--icu4x_version', default='latest')
  parser.add_argument('--icu4c_version', default='latest')
  parser.add_argument('--icu4j_version', default='latest')

  # Base version to test on version of ICU requested
  parser.add_argument('--icu_version', default='latest')

  parser.add_argument(
      '--custom_testfile', default=None, action='extend', nargs='*',
      help='full path to test data file in JSON format')

  parser.add_argument(
      '--progress_interval',
      help="Interval between progress output printouts", default=None)

  parser.add_argument('--debug_level', default=None)

  parser.add_argument('--ignore', default=None)

def argsTestData():
  tests = [
      ['--test_type', 'collation'],
      ['--test_type', 'collation', '-t', 'decimal_fmt'],
      ['--test_type', 'collation', '--test_type', 'decimal_fmt', 'number_fmt', 'display_names',
       'lang_names',
       'likely_subtags',
       'plural_rules',
       'segmenter'],
      ['--test', 'collation', 'ALL', 'decimal_fmt'],

      ['--test_type', 'datetime_fmt'],
      ['--test_type', 'ALL'],
      '--type ALL decimal_fmt --exec a b c d'.split(),

      ['--exec', 'node'],
      ['--exec node rust /bin/mytest'],
      '--exec node --test_type decimal_fmt --icu 71 --cldr 40'.split(),
      ['--exec', 'python3 py/exec.py'],
      '--test_random 1234'.split(),
      ['--exec', '--custom_testfile', 'testData/customtest1.json',
       'testData/customtest2.json',
       'testData/customtest3.json'],
  ]
  return tests

def main(args):

  argparse = DdtArgs()

  tests = argsTestData()
  for test in tests:
    try:
      logging.debug('Args = %s' % test)

      result = argparse.parse(test)
      logging.debug('  OPTIONS = %s' % argparse.options)
    except BaseException as err:
      logging.error(' ERROR: %s ' % err)

if __name__ == "__main__":
    main(sys.argv)
